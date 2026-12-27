// SPDX-License-Identifier: AGPL-3.0-or-later

//! The files of a drop on Linux (0090/FR-010). The web view there tells the
//! page that a drop holds files and gives it none. GTK still names them, so
//! the core remembers the files of the last drop and reads them for the page.
//! The page never names or sees a path: it asks by the number of the drop and
//! the place of the file in it, and gets each file once.
//!
//! The addresses of a drag are only text of its source. A web page in a browser
//! can offer a link and mean a private file, and nothing in the drag tells such
//! a source from a file manager. So a file that a person would not expect to
//! hand over this way is refused, and Attach stays for it.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gtk::glib;
use gtk::prelude::{DragContextExtManual, WidgetExt};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::{App, Manager, State};
use thiserror::Error;

use crate::api_error::{ApiError, DROPPED_FILE_FAILED};
use crate::attachment_copies::MAX_COPY_BYTES;

const WINDOW_LABEL: &str = "main";
const LOCAL_HOST: &str = "localhost";

#[derive(Debug, Error)]
enum DropError {
    #[error("the drop is over; drop the file again")]
    Gone,
    #[error("it is not a regular file")]
    NotRegular,
    #[error("it is hidden or in a hidden folder. Use Attach to add it")]
    Hidden,
    #[error("it is a link to a file in another folder. Use Attach to add it")]
    LinkAway,
    #[error("it cannot be read: {0}")]
    Read(#[from] io::Error),
}

impl From<DropError> for ApiError {
    fn from(error: DropError) -> Self {
        Self::new(DROPPED_FILE_FAILED, error.to_string())
    }
}

#[derive(Default)]
struct LastDrop {
    number: u32,
    /// `None` for a file that the page already took.
    files: Vec<Option<PathBuf>>,
}

/// The files of the last drop on the window. The next drop replaces them.
#[derive(Clone, Default)]
pub struct FileDrops(Arc<Mutex<LastDrop>>);

/// What the page learns of a drop.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct DroppedFiles {
    drop_number: u32,
    names: Vec<String>,
}

impl FileDrops {
    fn locked(&self) -> MutexGuard<'_, LastDrop> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn keep(&self, files: Vec<PathBuf>) {
        let mut last = self.locked();
        last.number = last.number.wrapping_add(1);
        last.files = files.into_iter().map(Some).collect();
    }

    fn names(&self) -> DroppedFiles {
        let last = self.locked();
        DroppedFiles {
            drop_number: last.number,
            names: last
                .files
                .iter()
                .map(|file| name_of(file.as_deref()))
                .collect(),
        }
    }

    fn take(&self, drop_number: u32, place: usize) -> Result<PathBuf, DropError> {
        let mut last = self.locked();
        if last.number != drop_number {
            return Err(DropError::Gone);
        }
        let file = last.files.get_mut(place).and_then(Option::take);
        file.ok_or(DropError::Gone)
    }
}

/// The name keeps its place in the list, also when its file is taken.
fn name_of(file: Option<&Path>) -> String {
    file.and_then(Path::file_name)
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Listens to the drags over the window. A drag that began in the window can
/// carry addresses that the page wrote, so only one of another program counts.
pub fn watch(app: &App) -> tauri::Result<()> {
    let drops = app.state::<FileDrops>().inner().clone();
    let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
        return Ok(());
    };
    window.with_webview(move |platform| {
        let web_view = platform.inner();
        let hovering = Rc::new(RefCell::new(Vec::new()));

        let named = Rc::clone(&hovering);
        web_view.connect_drag_data_received(move |_, drag, _, _, data, _, _| {
            let addresses = data.uris();
            if !addresses.is_empty() && drag.drag_get_source_widget().is_none() {
                *named.borrow_mut() = local_files(&addresses);
            }
        });

        // GTK sends the leave of a drop right before the drop itself.
        let left = Rc::clone(&hovering);
        web_view.connect_drag_leave(move |_, _, _| {
            let left = Rc::clone(&left);
            glib::idle_add_local_once(move || left.borrow_mut().clear());
        });

        // False leaves the drop to the web view, which tells the page of it.
        web_view.connect_drag_drop(move |_, _, _, _, _| {
            drops.keep(hovering.take());
            false
        });
    })
}

/// The files of this machine among the addresses.
fn local_files(addresses: &[glib::GString]) -> Vec<PathBuf> {
    addresses
        .iter()
        .filter_map(|address| glib::filename_from_uri(address).ok())
        .filter(|(_, host)| host.as_ref().is_none_or(|host| is_this_machine(host)))
        .map(|(path, _)| path)
        .collect()
}

fn is_this_machine(host: &str) -> bool {
    host == LOCAL_HOST || host == glib::host_name().as_str()
}

/// The file itself, without links, if a drop may hand it over.
fn allowed_file(path: &Path, home: &Path) -> Result<PathBuf, DropError> {
    let file = path.canonicalize()?;
    let real_home = home.canonicalize().unwrap_or_else(|_| home.to_owned());
    if is_hidden(path, home) || is_hidden(&file, &real_home) {
        return Err(DropError::Hidden);
    }
    let folder = path.parent().unwrap_or(path).canonicalize()?;
    if !file.starts_with(folder) {
        return Err(DropError::LinkAway);
    }
    // Asked before the open, which waits for ever on a named pipe.
    if !fs::metadata(&file)?.is_file() {
        return Err(DropError::NotRegular);
    }
    Ok(file)
}

/// Whether the file is hidden, or a folder between it and the home folder is.
fn is_hidden(path: &Path, home: &Path) -> bool {
    let is_dotted = |name: &OsStr| name.as_encoded_bytes().starts_with(b".");
    path.file_name().is_some_and(is_dotted)
        || path
            .strip_prefix(home)
            .is_ok_and(|inner| inner.iter().any(is_dotted))
}

/// Reads one byte more than an attachment may have, so that the page refuses
/// a larger file with its own rule and the core never holds all of it.
fn read_file(path: &Path) -> Result<Vec<u8>, DropError> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_COPY_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Names the files of the last drop, in its order.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "a command gets its state by value"
)]
pub fn dropped_files(drops: State<'_, FileDrops>) -> DroppedFiles {
    drops.names()
}

/// Gives the bytes of one dropped file, once.
#[tauri::command]
pub async fn read_dropped_file(
    drops: State<'_, FileDrops>,
    drop_number: u32,
    place: usize,
) -> Result<Response, ApiError> {
    let path = drops.take(drop_number, place)?;
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        allowed_file(&path, &glib::home_dir()).and_then(|file| read_file(&file))
    })
    .await
    .map_err(|error| ApiError::new(DROPPED_FILE_FAILED, error.to_string()))??;
    Ok(Response::new(bytes))
}

#[cfg(test)]
#[path = "file_drops.tests.rs"]
mod tests;
