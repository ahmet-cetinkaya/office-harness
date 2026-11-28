// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use board_application::common::interfaces::BoardStore;
use board_application::services::{BoardLock, CreateCard, GetCard, ListBoard, MoveCard};
use board_infrastructure::persistence::BoardRepository;
use board_presentation::BoardHandlers;
use rusqlite::Connection;

/// The board module's handlers over the office database.
pub struct BoardServices {
    pub handlers: Arc<BoardHandlers>,
}

/// Builds the board services over the one database connection. The create and
/// move use cases share one lock, so every change of the board runs one at a
/// time in the order it arrives.
#[must_use]
pub fn build_board_services(connection: Arc<Mutex<Connection>>) -> BoardServices {
    let store: Arc<dyn BoardStore> = Arc::new(BoardRepository::new(connection));
    let lock = BoardLock::default();
    BoardServices {
        handlers: Arc::new(BoardHandlers::new(
            ListBoard::new(Arc::clone(&store)),
            GetCard::new(Arc::clone(&store)),
            CreateCard::new(Arc::clone(&store), lock.clone()),
            MoveCard::new(store, lock),
        )),
    }
}
