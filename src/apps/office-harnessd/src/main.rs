// SPDX-License-Identifier: AGPL-3.0-or-later

// The server has no console window on Windows; messages go to `server.log`
// and the exit code (D13). Unverified on Windows: the process tests read the
// second server's stderr, which the parent passes down as an explicit handle.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use office_harnessd::bootstrap::{self, MoveOutcome, ServerLog, Services, StartupError};
use office_harnessd::cli;
use office_harnessd::config::Config;
use office_harnessd::confine;
use office_harnessd::server::{RestartSignal, Server, ServerOptions};
use tokio::sync::oneshot;
use wire::{DEVELOPMENT_BUILD_ARGUMENT, IS_DEVELOPMENT_BUILD};

fn main() -> ExitCode {
    let mut arguments: Vec<_> = env::args_os().skip(1).collect();
    if IS_DEVELOPMENT_BUILD
        && arguments
            .first()
            .is_some_and(|first| first == DEVELOPMENT_BUILD_ARGUMENT)
    {
        arguments.remove(0);
    }
    // Before the async runtime and before anything that opens the data
    // folder, the server file, or the log: the sender starts no extra
    // threads of its own and its time budget starts at once.
    if arguments
        .first()
        .is_some_and(|first| first == cli::hook_report::HOOK_REPORT)
    {
        return cli::hook_report::run(&arguments[1..]);
    }
    // The shim makes a user namespace, which a process with more than one
    // thread cannot (0080 D3).
    if let Some(first) = arguments.first() {
        if first == confine::CONFINE {
            return confine::run_shim(&arguments[1..]);
        }
        if first == confine::CONFINE_STAGE {
            return confine::run_stage(&arguments[1..]);
        }
        if first == confine::CONFINE_INIT {
            return confine::run_init(&arguments[1..]);
        }
        if first == confine::CONFINE_EXEC {
            return confine::run_exec(&arguments[1..]);
        }
    }
    run_with_runtime(arguments)
}

#[tokio::main]
async fn run_with_runtime(arguments: Vec<OsString>) -> ExitCode {
    if arguments
        .first()
        .is_some_and(|first| first == cli::agent_call::AGENT_CALL)
    {
        return cli::agent_call::run(&arguments[1..]).await;
    }
    if let Some((command, rest)) = cli::split_command(&arguments) {
        return cli::run(command, rest);
    }
    // The start futures hold every service the server builds, which is large.
    match Box::pin(run(arguments)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("office-harnessd: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}

async fn run(arguments: Vec<OsString>) -> Result<(), StartupError> {
    bootstrap::enable_os_keyring();
    let mut config = Config::load(arguments)?;
    // The lock comes first: the move of the private files runs only while
    // this server is the only one for the data folder (0080/FR-004).
    let _instance = match lock_data_folder(&config) {
        Ok(lock) => lock,
        Err(error) => {
            log_startup_failure(&config, &error);
            return Err(error);
        }
    };
    let moved = bootstrap::move_private_files(&config);
    config = match &moved {
        Ok(outcome) => Config {
            layout: outcome.layout(),
            ..config
        },
        Err(_) => config.with_layout_of_unmoved_files(),
    };
    let log = bootstrap::open_log(&config)?;
    let outcome = match moved {
        Ok(moved) => {
            log_move(&log, &moved);
            Box::pin(start_and_wait(&config, &log)).await
        }
        Err(error) => Err(error),
    };
    if let Err(error) = &outcome {
        log.error(&error.to_string());
    }
    outcome
}

fn lock_data_folder(config: &Config) -> Result<bootstrap::InstanceLock, StartupError> {
    private_fs::create_private_dir_all(&config.data_folder)?;
    bootstrap::acquire_single_instance(config)
}

/// A refusal before the log of this start opened still goes to the log of
/// the office, where the person looks for it. The move has not run yet, so
/// the log is where the files still are: a `server.log` made in `private/`
/// now would meet the old one at the next move and refuse that start.
fn log_startup_failure(config: &Config, error: &StartupError) {
    if let Ok(log) = bootstrap::open_log(&config.with_layout_of_unmoved_files()) {
        log.error(&error.to_string());
    }
}

fn log_moved(log: &ServerLog, names: &[&str]) {
    log.info(&format!(
        "the private files moved into the private folder: {}",
        names.join(", ")
    ));
}

fn log_move(log: &ServerLog, moved: &MoveOutcome) {
    match moved {
        MoveOutcome::NothingToMove => {}
        MoveOutcome::Moved(names) => log_moved(log, names),
        MoveOutcome::MovedWithoutNote { names, reason } => {
            log_moved(log, names);
            log.error(&format!(
                "the note file about the move was not written: {reason}"
            ));
        }
        MoveOutcome::NotFinished(reason) => log.error(&format!(
            "the private files stay beside server.json, because the move did not finish: {reason}"
        )),
    }
}

async fn start_and_wait(config: &Config, log: &ServerLog) -> Result<(), StartupError> {
    let services = bootstrap::start(config, log)?;
    let server = Server::bind(config, &services, log, ServerOptions::default()).await?;
    log.info(&format!("server started on port {}", server.port()));
    serve_until_stopped(server, &services, log).await?;
    log.info("server stopped");
    Ok(())
}

/// Serves until the OS asks the server to stop, or a client sends
/// `server.restart`. The running agents end first, then the connections
/// close, `server.json` goes, and the server exits. A signal handler that
/// cannot be installed stops the server and is reported as its own failure.
async fn serve_until_stopped(
    server: Server,
    services: &Services,
    log: &ServerLog,
) -> Result<(), StartupError> {
    let restart = server.restart_signal();
    let (stop, stopped) = oneshot::channel::<()>();
    let serving = server.serve(async move {
        let _ = stopped.await;
    });
    tokio::pin!(serving);
    tokio::select! {
        outcome = &mut serving => Ok(outcome?),
        reason = wait_for_stop_request(&restart, log) => {
            bootstrap::interrupt_running_agents(services, log).await;
            let _ = stop.send(());
            serving.await?;
            reason
        }
    }
}

async fn wait_for_stop_request(
    restart: &RestartSignal,
    log: &ServerLog,
) -> Result<(), StartupError> {
    tokio::select! {
        signal = bootstrap::wait_for_shutdown_signal() => {
            signal.map_err(StartupError::SignalHandler)
        }
        () = restart.requested() => {
            log.info("restart requested by a client");
            Ok(())
        }
    }
}
