// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
use std::path::PathBuf;

use agent_domain::value_objects::SettingKey;
use agent_infrastructure::persistence::{
    LEDGER_TABLE, SCRIPTS, SettingsRepository, SharedConnection,
};
use office_harnessd::bootstrap::{self, LoginSetup, ServerLog, Services};
use office_harnessd::config::Config;
use office_harnessd::server::{Server, ServerOptions};
use tempfile::TempDir;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// A server that listens in this test's runtime, on its own data folder.
pub struct RunningOffice {
    pub config: Config,
    /// Boxed: the services are large enough to push every test future past
    /// the clippy size limit.
    pub services: Box<Services>,
    pub log: ServerLog,
    pub port: u16,
    pub server: Option<Server>,
    _folder: TempDir,
}

/// A server that serves in a task and stops on `stop`.
pub struct ServingOffice {
    pub office: RunningOffice,
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

pub async fn bind_office(options: ServerOptions) -> RunningOffice {
    // Sessions start through the real shim, as in the app (0080).
    let login = LoginSetup {
        session_shim: Some(env!("CARGO_BIN_EXE_office-harnessd").into()),
        ..LoginSetup::detect()
    };
    bind_office_with(options, login, None).await
}

/// Binds with the given login environment, and with the quiet period (in
/// milliseconds) stored as a setting before the server starts, when given.
pub async fn bind_office_with(
    options: ServerOptions,
    login: LoginSetup,
    quiet_period_ms: Option<u64>,
) -> RunningOffice {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config::at(folder.path().join("office"));
    let log = bootstrap::open_log(&config).expect("log");
    if let Some(quiet_period_ms) = quiet_period_ms {
        store_quiet_period(&config, quiet_period_ms);
    }
    let services = bootstrap::start_with(&config, &log, login).expect("start");
    let server = Server::bind(&config, &services, &log, options)
        .await
        .expect("bind");
    RunningOffice {
        port: server.port(),
        config,
        services: Box::new(services),
        log,
        server: Some(server),
        _folder: folder,
    }
}

fn store_quiet_period(config: &Config, quiet_period_ms: u64) {
    let mut connection = bootstrap::open_database(&config.database_path()).expect("database");
    bootstrap::run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("migrations");
    let settings = SettingsRepository::new(SharedConnection::new(connection));
    let mut stored = settings.load().expect("settings");
    stored
        .set_from_text(SettingKey::QuietPeriodMs, &quiet_period_ms.to_string())
        .expect("quiet period");
    settings.save(&stored).expect("save");
}

/// Binds and starts serving.
pub async fn serve_office(options: ServerOptions) -> ServingOffice {
    serve_bound(bind_office(options).await)
}

/// Binds with the given login environment and starts serving.
pub async fn serve_office_with(
    options: ServerOptions,
    login: LoginSetup,
    quiet_period_ms: Option<u64>,
) -> ServingOffice {
    serve_bound(bind_office_with(options, login, quiet_period_ms).await)
}

pub fn serve_bound(mut office: RunningOffice) -> ServingOffice {
    let server = office.server.take().expect("bound server");
    let (stop, stopped) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        server
            .serve(async move {
                let _ = stopped.await;
            })
            .await
            .expect("serve");
    });
    ServingOffice { office, stop, task }
}

/// Starts a server again on the data folder of a stopped one, as a restart of
/// the server process does: new services over the same database.
pub async fn serve_again(stopped: RunningOffice, login: LoginSetup) -> ServingOffice {
    // Boxed: the services of the stopped office make this future large.
    Box::pin(serve_again_with(stopped, login, ServerOptions::default())).await
}

/// As `serve_again`, with the options the new server runs with.
pub async fn serve_again_with(
    stopped: RunningOffice,
    login: LoginSetup,
    options: ServerOptions,
) -> ServingOffice {
    end_writes(&stopped);
    let RunningOffice {
        config,
        log,
        _folder: folder,
        ..
    } = stopped;
    let services = bootstrap::start_with(&config, &log, login).expect("restart");
    let server = Server::bind(&config, &services, &log, options)
        .await
        .expect("bind");
    serve_bound(RunningOffice {
        port: server.port(),
        config,
        services: Box::new(services),
        log,
        server: Some(server),
        _folder: folder,
    })
}

/// A stopped server process writes nothing any more. Here its tasks live on in
/// the test process and still see the exit of its agents, so without this a
/// late exit marks the session that the next server started as failed.
fn end_writes(stopped: &RunningOffice) {
    stopped
        .services
        .database
        .handle()
        .lock()
        .expect("database of the stopped server")
        .pragma_update(None, "query_only", true)
        .expect("read-only database");
}

/// The mode of the private folder, which the server checks.
#[cfg(unix)]
const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// The data of a live office at one instant, as a kill of the server process
/// leaves it: every committed row, and no step of a stop. A kill cannot be
/// made inside the test process, and a server that is only dropped would go
/// on typing and writing rows in the shared file, so the test copies the
/// database through SQLite (one consistent read) and starts the next server
/// on the copy without the process identities of the live agents. What the
/// live office does after the copy reaches the old folder alone.
pub struct CrashImage {
    pub config: Config,
    _folder: TempDir,
}

impl CrashImage {
    pub fn of(live: &RunningOffice) -> Self {
        let folder = tempfile::tempdir().expect("image folder");
        let config = Config::at(folder.path().join("office"));
        let private_folder = config.private_folder_path();
        fs::create_dir_all(&private_folder).expect("image data folder");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // The server uses a private folder that only its owner opens.
            fs::set_permissions(
                &private_folder,
                fs::Permissions::from_mode(PRIVATE_FOLDER_MODE),
            )
            .expect("private folder mode");
        }
        let source =
            rusqlite::Connection::open(live.config.database_path()).expect("live database");
        source
            .busy_timeout(IMAGE_BUSY_TIMEOUT)
            .expect("busy timeout");
        source
            .execute(
                "VACUUM INTO ?1",
                [config.database_path().to_str().expect("utf-8 path")],
            )
            .expect("copy of the database");
        // The process identities in the copy are the live office's own
        // agents; the leftover sweep of the image server would end them.
        rusqlite::Connection::open(config.database_path())
            .expect("image database")
            .execute("DELETE FROM agent_session_processes", [])
            .expect("forget the live processes");
        Self {
            config,
            _folder: folder,
        }
    }

    /// Starts a server on the image.
    pub async fn serve(self, login: LoginSetup, options: ServerOptions) -> ServingOffice {
        let Self {
            config,
            _folder: folder,
        } = self;
        let log = bootstrap::open_log(&config).expect("log");
        let services = bootstrap::start_with(&config, &log, login).expect("restart");
        let server = Box::pin(Server::bind(&config, &services, &log, options))
            .await
            .expect("bind");
        serve_bound(RunningOffice {
            port: server.port(),
            config,
            services: Box::new(services),
            log,
            server: Some(server),
            _folder: folder,
        })
    }
}

/// Generous, because the wait ends when the database is free.
const IMAGE_BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Ends the server the way the stop path of the process does: the agents are
/// interrupted, so every entry stays kept, and the server stops.
pub async fn stop_normally(serving: ServingOffice) -> RunningOffice {
    bootstrap::interrupt_running_agents(&serving.office.services, &serving.office.log).await;
    serving.stop().await
}

impl RunningOffice {
    pub fn token(&self) -> String {
        std::fs::read_to_string(self.config.token_path()).expect("token file")
    }

    pub fn log_text(&self) -> String {
        std::fs::read_to_string(self.config.log_path()).expect("log file")
    }

    pub fn server_file_path(&self) -> PathBuf {
        self.config.server_file_path()
    }
}

impl ServingOffice {
    /// Stops the server and waits until it has closed every connection.
    pub async fn stop(self) -> RunningOffice {
        let _ = self.stop.send(());
        self.task.await.expect("server task");
        self.office
    }
}
