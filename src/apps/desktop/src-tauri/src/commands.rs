// SPDX-License-Identifier: AGPL-3.0-or-later

//! The commands the webview may call. The list is also in `build.rs` and in
//! `capabilities/default.json`; a command that is in none of them cannot be
//! called.

// Tauri hands each command its managed state by value.
#![allow(clippy::needless_pass_by_value)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use serde_json::{Map, Value};
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, Request};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use wire::{APP_IDENTITY, OFFICE_NOT_COPIED_EXIT_CODE, OFFICE_NOT_UPGRADED_EXIT_CODE};

use crate::api_error::{
    APP_ICON_FAILED, ATTACHMENT_COPY_FAILED, ApiError, CORE_ONLY_REQUEST, EDITOR_FAILED,
    EDITOR_NOT_FOUND, EDITOR_NOT_SET, FOLDER_PICK_FAILED, LINK_OPEN_FAILED, LOGIN_START_FAILED,
    MEMORY_EXPORT_FAILED, OFFICE_FILE_FAILED, START_FAILED, START_TIMEOUT, TEMPLATE_FILE_FAILED,
    WINDOW_TITLE_FAILED,
};
use crate::app_icon;
use crate::attachment_copies::{self, CopyFolder};
use crate::body_links;
use crate::channels;
use crate::code_editor::{self, OpenEditorError};
use crate::connection::{Connection, ConnectionState};
use crate::memory_export;
use crate::office_files;
use crate::office_transfer;
use crate::repository_links;
use crate::server_process::{self, LoginStartError, ServerExit};
use crate::system_info;
use crate::system_programs;
use crate::template_files;

/// The machine name when the system gives none; the server uses the same one.
const FALLBACK_MACHINE_NAME: &str = "localhost";

/// The longest "start server" waits for the new server to answer while its
/// process is alive. A first start on a slow machine took 31 s to be ready, so
/// the limit leaves a wide margin; a server that exits ends the wait at once.
const START_WAIT: Duration = Duration::from_secs(90);

/// How often the wait looks at whether the server process has exited.
const START_POLL: Duration = Duration::from_millis(500);

const OFFICE_NOT_COPIED: &str = "This version must upgrade your office, and it could not make a copy first. Nothing was changed. The version that you used before can still open your office.";
const OFFICE_NOT_UPGRADED: &str = "The upgrade of your office failed. Nothing was changed. The version that you used before can still open your office.";

/// The window title without a count; a release build has the one in
/// `tauri.conf.json`.
const APP_TITLE: &str = APP_IDENTITY.application;

/// The office setting that names the code editor program (0043).
const CODE_EDITOR_SETTING: &str = "code_editor";

/// The name that the save dialog offers for the export file.
const EXPORT_FILE_NAME: &str = "office-harness-templates.json";
const OFFICE_FILE_NAME: &str = "office-backup.json";
const OFFICE_FILE_FILTER: &str = "Office backup";

/// The title that shows how many agents need the user (0008 D7).
fn window_title(count: u32) -> String {
    if count == 0 {
        APP_TITLE.to_owned()
    } else {
        format!("{APP_TITLE} ({count})")
    }
}

#[tauri::command]
pub fn watch_connection(connection: State<'_, Connection>, on_state: Channel<ConnectionState>) {
    channels::forward_state(connection.subscribe_state(), on_state);
}

#[tauri::command]
pub fn watch_events(connection: State<'_, Connection>, on_event: Channel<Value>) {
    channels::forward_events(connection.subscribe_events(), on_event);
}

#[tauri::command]
pub fn watch_terminal_frames(
    connection: State<'_, Connection>,
    on_frame: Channel<InvokeResponseBody>,
) {
    channels::forward_frames(connection.subscribe_frames(), on_frame);
}

#[tauri::command]
pub async fn send_request(
    connection: State<'_, Connection>,
    kind: String,
    fields: Option<Map<String, Value>>,
) -> Result<Value, ApiError> {
    refuse_core_only_kind(&kind)?;
    connection.request(kind, fields.unwrap_or_default()).await
}

/// The chunk, page, preview, and confirm kinds carry the office file text or
/// start its loops, which never pass the webview (0061 D6); only the core
/// commands below send them.
fn refuse_core_only_kind(kind: &str) -> Result<(), ApiError> {
    if office_transfer::is_core_only_kind(kind) {
        return Err(ApiError::new(
            CORE_ONLY_REQUEST,
            format!("{kind} is sent by the app core only"),
        ));
    }
    Ok(())
}

#[tauri::command]
pub fn retry_connection(connection: State<'_, Connection>) {
    connection.retry_now();
}

fn start_failed(error: impl std::fmt::Display) -> ApiError {
    ApiError::new(START_FAILED, error.to_string())
}

#[tauri::command]
pub async fn start_server(connection: State<'_, Connection>) -> Result<(), ApiError> {
    let server_exit = tokio::task::spawn_blocking(server_process::start_with_fresh_login_copy)
        .await
        .map_err(start_failed)?
        .map_err(start_failed)?;
    connection.retry_now();
    tauri::async_runtime::spawn(run_once_served(
        connection.inner().clone(),
        Arc::clone(&server_exit),
        server_process::refresh_login_start_quietly,
    ));
    if wait_while_server_runs(&connection, &server_exit, START_WAIT).await {
        return Ok(());
    }
    Err(unanswered_start(server_exit.get().copied().flatten()))
}

/// Runs `work` when the started server serves the office, however long its
/// upgrade takes, and never when the start failed. The login item takes a new
/// version only then, because an office that is not upgraded yet still belongs
/// to the version before (0122).
async fn run_once_served(
    connection: Connection,
    server_exit: ServerExit,
    work: impl FnOnce() + Send + 'static,
) {
    if wait_while_server_runs(&connection, &server_exit, Duration::MAX).await {
        // Dropping the handle does not end the work.
        drop(tauri::async_runtime::spawn_blocking(work));
    }
}

/// What the person reads when no server answered. The exit codes of an upgrade
/// that did not happen have their own texts (0122/FR-002).
fn unanswered_start(exit_code: Option<i32>) -> ApiError {
    match exit_code {
        Some(code) if code == i32::from(OFFICE_NOT_COPIED_EXIT_CODE) => {
            ApiError::new(START_FAILED, OFFICE_NOT_COPIED)
        }
        Some(code) if code == i32::from(OFFICE_NOT_UPGRADED_EXIT_CODE) => {
            ApiError::new(START_FAILED, OFFICE_NOT_UPGRADED)
        }
        _ => ApiError::new(
            START_TIMEOUT,
            "The server started but did not answer in time. Its log file in the office data folder says why.",
        ),
    }
}

/// True when the connection settled. It keeps waiting up to `limit` while the
/// server process runs, and gives up once that process has exited and the
/// connection still has not settled. A process that exits because another
/// server is already running does not end the wait: that server may still be
/// booting, and it is the one the connection waits for.
async fn wait_while_server_runs(
    connection: &Connection,
    server_exit: &OnceLock<Option<i32>>,
    limit: Duration,
) -> bool {
    let started_at = Instant::now();
    loop {
        if connection.wait_until_settled(START_POLL).await {
            return true;
        }
        if started_at.elapsed() >= limit || ended_for_another_reason(server_exit) {
            return false;
        }
    }
}

/// True when the started server has exited for any reason but finding another
/// server already running.
fn ended_for_another_reason(server_exit: &OnceLock<Option<i32>>) -> bool {
    server_exit
        .get()
        .is_some_and(|code| *code != Some(server_process::ALREADY_RUNNING_EXIT_CODE))
}

/// The sidecar runs for a moment and may touch the OS, so it must not hold
/// up the command threads of the UI.
async fn run_login_start<Answer: Send + 'static>(
    work: fn() -> Result<Answer, LoginStartError>,
) -> Result<Answer, ApiError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| ApiError::new(LOGIN_START_FAILED, error.to_string()))?
        .map_err(|error| ApiError::new(LOGIN_START_FAILED, error.to_string()))
}

#[tauri::command]
pub async fn register_login_start() -> Result<(), ApiError> {
    run_login_start(server_process::register_login_start).await
}

#[tauri::command]
pub async fn login_start_status() -> Result<bool, ApiError> {
    run_login_start(server_process::is_login_start_registered).await
}

/// Takes only a number, so the webview cannot set any other title text, and
/// needs no broad window permission (0008 D7).
#[tauri::command]
pub fn set_window_title(window: WebviewWindow, count: u32) -> Result<(), ApiError> {
    window
        .set_title(&window_title(count))
        .map_err(|error| ApiError::new(WINDOW_TITLE_FAILED, error.to_string()))
}

/// Shows the icon of the picked palette in the running icons (0071/FR-002).
/// The body is the PNG that the webview drew; `app_icon` keeps it to one
/// small size. The webview drops a refusal: an icon that the system keeps is
/// not an error (0071/FR-009).
#[tauri::command]
pub fn set_app_icon(window: WebviewWindow, request: Request<'_>) -> Result<(), ApiError> {
    let InvokeBody::Raw(png) = request.body() else {
        return Err(ApiError::new(
            APP_ICON_FAILED,
            "the icon must be raw PNG bytes",
        ));
    };
    let icon = app_icon::decode_icon(png)
        .map_err(|error| ApiError::new(APP_ICON_FAILED, error.to_string()))?;
    window
        .set_icon(icon)
        .map_err(|error| ApiError::new(APP_ICON_FAILED, error.to_string()))?;
    #[cfg(target_os = "macos")]
    {
        let png = png.clone();
        window
            .run_on_main_thread(move || app_icon::show_dock_icon(&png))
            .map_err(|error| ApiError::new(APP_ICON_FAILED, error.to_string()))?;
    }
    Ok(())
}

/// The name of the machine that runs the office. The app and the server run
/// on one machine (0031/A8), so the status bar reads it here and not from the
/// server. The name stays "localhost" for a machine that has none.
#[tauri::command]
pub fn machine_name() -> String {
    let name = gethostname::gethostname()
        .to_string_lossy()
        .trim()
        .to_owned();
    if name.is_empty() {
        FALLBACK_MACHINE_NAME.to_owned()
    } else {
        name
    }
}

/// The system values of the Report window and the values that the issue text
/// must remove (0072/D4). The webview adds the renderer and the agent kinds.
#[tauri::command]
pub fn system_info() -> system_info::SystemInfo {
    system_info::read(machine_name())
}

/// What an export did. A closed dialog is not a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportOutcome {
    Saved,
    Cancelled,
}

fn template_file_failure(error: &template_files::TemplateFileError) -> ApiError {
    ApiError::new(TEMPLATE_FILE_FAILED, error.to_string())
}

/// `None` when the user closes the dialog. A path the dialog cannot name as a
/// local path is a failure with `code`.
fn picked_path(
    picked: Option<tauri_plugin_dialog::FilePath>,
    code: &str,
) -> Result<Option<PathBuf>, ApiError> {
    picked
        .map(|file| {
            file.into_path()
                .map_err(|error| ApiError::new(code, error.to_string()))
        })
        .transpose()
}

/// Takes no path: it writes only to the path the user picks in its own save
/// dialog, so the webview cannot write any other file (0009 D6).
#[tauri::command]
pub async fn export_templates_file(
    app: AppHandle,
    contents: String,
) -> Result<ExportOutcome, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = app
            .dialog()
            .file()
            .add_filter("Template file", &["json"])
            .set_file_name(EXPORT_FILE_NAME)
            .blocking_save_file();
        let Some(path) = picked_path(picked, TEMPLATE_FILE_FAILED)? else {
            return Ok(ExportOutcome::Cancelled);
        };
        template_files::write_export_file(&path, &contents)
            .map_err(|error| template_file_failure(&error))?;
        Ok(ExportOutcome::Saved)
    })
    .await
    .map_err(|error| ApiError::new(TEMPLATE_FILE_FAILED, error.to_string()))?
}

/// Takes no path: it reads only the path the user picks in its own open
/// dialog. The answer is the text, or `None` when the user closes the dialog.
#[tauri::command]
pub async fn import_templates_file(app: AppHandle) -> Result<Option<String>, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = app
            .dialog()
            .file()
            .add_filter("Template file", &["json"])
            .blocking_pick_file();
        picked_path(picked, TEMPLATE_FILE_FAILED)?
            .map(|path| {
                template_files::read_import_file(&path)
                    .map_err(|error| template_file_failure(&error))
            })
            .transpose()
    })
    .await
    .map_err(|error| ApiError::new(TEMPLATE_FILE_FAILED, error.to_string()))?
}

fn office_file_failure(error: &office_files::OfficeFileError) -> ApiError {
    ApiError::new(OFFICE_FILE_FAILED, error.to_string())
}

fn office_task_failure(error: impl std::fmt::Display) -> ApiError {
    ApiError::new(OFFICE_FILE_FAILED, error.to_string())
}

/// Takes no path: it writes only to the path the person picks in its own
/// save dialog, never inside the data folder of the server. It pulls the
/// prepared export and saves it owner-only (0061 D11). It answers the name of
/// the saved file, never its folder, or `None` when the dialog is closed.
/// After a save the webview sends `office.export.done`; after `None`,
/// `cancel`.
#[tauri::command]
pub async fn export_office_file(
    app: AppHandle,
    connection: State<'_, Connection>,
    export_id: String,
) -> Result<Option<String>, ApiError> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let picked = app
            .dialog()
            .file()
            .add_filter(OFFICE_FILE_FILTER, &["json"])
            .set_file_name(OFFICE_FILE_NAME)
            .blocking_save_file();
        picked_path(picked, OFFICE_FILE_FAILED)
    })
    .await
    .map_err(office_task_failure)??;
    let Some(target) = picked else {
        return Ok(None);
    };
    let file_name = target
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let bytes = office_transfer::download_export(connection.inner(), &export_id).await?;
    let data_folder = connection.data_folder_path();
    tauri::async_runtime::spawn_blocking(move || {
        office_files::write_export_file(&target, &bytes, &data_folder)
    })
    .await
    .map_err(office_task_failure)?
    .map_err(|error| office_file_failure(&error))?;
    Ok(Some(file_name))
}

/// Takes no path: it reads only the file the person picks in its own open
/// dialog, sends it to the server in chunks, and answers the upload id, or
/// `None` when the dialog is closed.
#[tauri::command]
pub async fn import_office_file(
    app: AppHandle,
    connection: State<'_, Connection>,
) -> Result<Option<String>, ApiError> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let picked = app
            .dialog()
            .file()
            .add_filter(OFFICE_FILE_FILTER, &["json"])
            .blocking_pick_file();
        picked_path(picked, OFFICE_FILE_FAILED)?
            .map(|path| {
                office_files::read_import_file(&path).map_err(|error| office_file_failure(&error))
            })
            .transpose()
    })
    .await
    .map_err(office_task_failure)??;
    let Some(bytes) = picked else {
        return Ok(None);
    };
    office_transfer::upload_import(connection.inner(), &bytes)
        .await
        .map(Some)
}

/// The whole preview of an uploaded file, joined from its pages, as
/// `{ import_id, preview }`; or the refusal of the file as the server sent it.
#[tauri::command]
pub async fn preview_office_import(
    connection: State<'_, Connection>,
    upload_id: String,
) -> Result<Value, ApiError> {
    office_transfer::preview_import(connection.inner(), &upload_id).await
}

/// Confirms the import and answers the whole result, joined from its pages;
/// or the refusal as the server sent it.
#[tauri::command]
pub async fn confirm_office_import(
    connection: State<'_, Connection>,
    import_id: String,
) -> Result<Value, ApiError> {
    office_transfer::confirm_import(connection.inner(), &import_id).await
}

/// Opens a page of the repository, or the support page, in the system browser
/// (0042). The core refuses any other address, so the webview cannot open
/// one. The launcher can wait a moment for the browser, so it runs off the
/// main thread.
#[tauri::command]
pub async fn open_repository_link(url: String) -> Result<(), ApiError> {
    tauri::async_runtime::spawn_blocking(move || repository_links::open_repository_link(&url))
        .await
        .map_err(|error| ApiError::new(LINK_OPEN_FAILED, error.to_string()))?
        .map_err(|error| ApiError::new(LINK_OPEN_FAILED, error.to_string()))
}

/// Opens a web or mail address of a card body or comment in the system
/// browser or mail program (0090/FR-005). The core refuses any other
/// address, so the webview cannot open a local file or a script address.
#[tauri::command]
pub async fn open_body_link(address: String) -> Result<(), ApiError> {
    tauri::async_runtime::spawn_blocking(move || body_links::open_body_link(&address))
        .await
        .map_err(|error| ApiError::new(LINK_OPEN_FAILED, error.to_string()))?
        .map_err(|error| ApiError::new(LINK_OPEN_FAILED, error.to_string()))
}

fn attachment_copy_failure(error: impl std::fmt::Display) -> ApiError {
    ApiError::new(ATTACHMENT_COPY_FAILED, error.to_string())
}

/// Opens a PDF with the system program from a copy that the core makes. The
/// webview sends only the bytes as the raw body: the core checks that they
/// start as a PDF, names and places the copy itself, and removes the copies of
/// earlier opens that are older than 24 hours (0090/D14).
#[tauri::command]
pub async fn open_attachment_copy(request: Request<'_>) -> Result<(), ApiError> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(attachment_copy_failure(
            "the file must be sent as raw bytes",
        ));
    };
    let bytes = bytes.clone();
    tauri::async_runtime::spawn_blocking(move || {
        CopyFolder::in_temp_dir().open_pdf(&bytes, SystemTime::now(), |path| {
            system_programs::open_with_default_program(path)
        })
    })
    .await
    .map_err(attachment_copy_failure)?
    .map_err(ApiError::from)
}

/// Takes no path: it writes only to the path that the person picks in its own
/// save dialog, never inside the data folder of the server. It reads the file
/// of the attachment from the office itself, so the webview never holds the
/// bytes. It answers the name of the saved file, never its folder, or `None`
/// when the dialog is closed.
#[tauri::command]
pub async fn save_attachment_copy(
    app: AppHandle,
    connection: State<'_, Connection>,
    attachment_id: String,
    file_name: String,
) -> Result<Option<String>, ApiError> {
    let offered = attachment_copies::suggested_file_name(&file_name);
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let picked = app
            .dialog()
            .file()
            .set_file_name(offered)
            .blocking_save_file();
        picked_path(picked, ATTACHMENT_COPY_FAILED)
    })
    .await
    .map_err(attachment_copy_failure)??;
    let Some(target) = picked else {
        return Ok(None);
    };
    let saved_name = target
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let bytes = attachment_copies::download_attachment(connection.inner(), &attachment_id).await?;
    let data_folder = connection.data_folder_path();
    tauri::async_runtime::spawn_blocking(move || {
        office_files::write_export_file(&target, &bytes, &data_folder)
    })
    .await
    .map_err(attachment_copy_failure)?
    .map_err(attachment_copy_failure)?;
    Ok(Some(saved_name))
}

/// The text of a picked folder. A folder whose name is not valid text is a
/// failure, because a lossy text would name another folder.
fn folder_text(folder: PathBuf) -> Result<String, ApiError> {
    folder
        .into_os_string()
        .into_string()
        .map_err(|_| ApiError::new(FOLDER_PICK_FAILED, "the folder name is not valid text"))
}

/// True while a folder dialog of the app is open.
static IS_FOLDER_DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

/// The app's one open folder dialog. The next dialog can open once it drops.
struct FolderDialogTurn;

impl FolderDialogTurn {
    /// `None` while another folder dialog is open.
    fn take() -> Option<Self> {
        IS_FOLDER_DIALOG_OPEN
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self)
    }
}

impl Drop for FolderDialogTurn {
    fn drop(&mut self) {
        IS_FOLDER_DIALOG_OPEN.store(false, Ordering::Release);
    }
}

/// Takes no path and reads no file: it answers only the folder that the user
/// picks in its own dialog, or `None` when the user closes the dialog. Only
/// one folder dialog opens at a time; a request while one is open answers
/// `None` (0041/FR-008). The window is the dialog's parent, which makes it
/// modal on Windows and macOS; a Linux portal or its fallback may ignore the
/// parent, so the one-at-a-time rule cannot rest on it.
#[tauri::command]
pub async fn pick_folder(window: WebviewWindow) -> Result<Option<String>, ApiError> {
    let Some(turn) = FolderDialogTurn::take() else {
        return Ok(None);
    };
    ask_for_folder(window, turn)
        .await?
        .map(folder_text)
        .transpose()
}

async fn ask_for_folder(
    window: WebviewWindow,
    turn: FolderDialogTurn,
) -> Result<Option<PathBuf>, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        let _turn = turn;
        let picked = window
            .dialog()
            .file()
            .set_parent(&window)
            .blocking_pick_folder();
        picked_path(picked, FOLDER_PICK_FAILED)
    })
    .await
    .map_err(|error| ApiError::new(FOLDER_PICK_FAILED, error.to_string()))?
}

/// What an export of a memory wrote, for the person to find it.
#[derive(Debug, Serialize)]
pub struct WrittenMemory {
    folder: String,
    file_count: usize,
}

/// Takes no path: it writes only into a new folder in the one that the person
/// picks in its own dialog (0101/FR-005). It answers `None` when the dialog is
/// closed, or while another folder dialog of the app is open.
#[tauri::command]
pub async fn export_memory_folder(
    window: WebviewWindow,
    connection: State<'_, Connection>,
    scope: Value,
) -> Result<Option<WrittenMemory>, ApiError> {
    let Some(turn) = FolderDialogTurn::take() else {
        return Ok(None);
    };
    let Some(parent) = ask_for_folder(window, turn).await? else {
        return Ok(None);
    };
    let export = memory_export::download(connection.inner(), &scope).await?;
    let data_folder = connection.data_folder_path();
    let file_count = export.file_count();
    let folder = tauri::async_runtime::spawn_blocking(move || {
        memory_export::write(&export, &parent, &data_folder)
    })
    .await
    .map_err(|error| ApiError::new(MEMORY_EXPORT_FAILED, error.to_string()))??;
    Ok(Some(WrittenMemory {
        folder: folder.to_string_lossy().into_owned(),
        file_count,
    }))
}

#[cfg(test)]
#[path = "commands.tests.rs"]
mod tests;

/// Opens a folder in the code editor of the `code_editor` setting (0043). The
/// program is read from the office here, never from the webview, so only a
/// value that the person saved runs, and only on a folder the office knows.
#[tauri::command]
pub async fn open_in_editor(
    connection: State<'_, Connection>,
    folder: String,
) -> Result<(), ApiError> {
    let mut fields = Map::new();
    fields.insert("key".to_owned(), Value::from(CODE_EDITOR_SETTING));
    let setting = connection
        .request("settings.get".to_owned(), fields)
        .await?;
    let program = setting
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let projects = connection
        .request("project.list".to_owned(), Map::new())
        .await?;
    let agents = connection
        .request("agent.list".to_owned(), Map::new())
        .await?;
    let office_folders = code_editor::office_folders(&projects, &agents);
    let folder = PathBuf::from(folder);
    code_editor::open_in_editor(program, &folder, &office_folders).map_err(|error| {
        let code = match error {
            OpenEditorError::NotSet => EDITOR_NOT_SET,
            OpenEditorError::NotFound => EDITOR_NOT_FOUND,
            OpenEditorError::NetworkFolder
            | OpenEditorError::UnknownFolder
            | OpenEditorError::NotAFolder
            | OpenEditorError::Spawn(_) => EDITOR_FAILED,
        };
        ApiError::new(code, error.to_string())
    })
}
