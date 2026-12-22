// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use board_application::common::interfaces::{BoardStore, OfficeDirectory};
use board_application::services::{
    AddComment, BoardLock, ClearGoneLinks, CreateCard, DeleteCard, DeleteComment, EditComment,
    GetCard, ListBoard, MoveCard, UpdateCard,
};
use board_infrastructure::persistence::BoardRepository;
use board_presentation::{BoardHandlers, BoardUseCases};
use rusqlite::Connection;

/// The board module's handlers over the office database.
pub struct BoardServices {
    pub handlers: Arc<BoardHandlers>,
}

/// Builds the board services over the one database connection. Every use case
/// that changes the board shares one lock, so the changes run one at a time in
/// the order they arrive. The directory tells the board which agents and
/// projects the office has.
#[must_use]
pub fn build_board_services(
    connection: Arc<Mutex<Connection>>,
    directory: Arc<dyn OfficeDirectory>,
) -> BoardServices {
    let store: Arc<dyn BoardStore> = Arc::new(BoardRepository::new(connection));
    let lock = BoardLock::default();
    BoardServices {
        handlers: Arc::new(BoardHandlers::new(BoardUseCases {
            list: ListBoard::new(Arc::clone(&store)),
            get: GetCard::new(Arc::clone(&store)),
            create: CreateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
            update: UpdateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
            move_card: MoveCard::new(Arc::clone(&store), lock.clone()),
            delete: DeleteCard::new(Arc::clone(&store), lock.clone()),
            add_comment: AddComment::new(Arc::clone(&store), lock.clone()),
            edit_comment: EditComment::new(Arc::clone(&store), lock.clone()),
            delete_comment: DeleteComment::new(Arc::clone(&store), lock.clone()),
            clear: ClearGoneLinks::new(store, directory, lock),
        })),
    }
}
