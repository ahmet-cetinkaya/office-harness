// SPDX-License-Identifier: AGPL-3.0-or-later

use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Instant;

use tempfile::TempDir;
use zbus::Guid;
use zbus::blocking::connection::Builder as BusBuilder;

use super::*;

const LONG: Duration = Duration::from_secs(30);

/// Answers the greeting of a client, as a bus does.
struct Greeter;

#[zbus::interface(name = "org.freedesktop.DBus")]
impl Greeter {
    #[expect(clippy::unused_self, reason = "a method of the bus interface")]
    fn hello(&self) -> &'static str {
        ":1.7"
    }
}

/// A notification service that takes a call and never answers it.
struct Silent;

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Silent {
    async fn notify(&self) {
        std::future::pending::<()>().await;
    }
}

struct Bus {
    path: PathBuf,
    guid: String,
    _folder: TempDir,
}

impl Bus {
    /// A bus for one client.
    fn start() -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("bus");
        let listener = UnixListener::bind(&path).expect("listener");
        let guid = Guid::generate();
        let announced = guid.to_string();
        thread::spawn(move || {
            let (client, _) = listener.accept().expect("client");
            let _bus = BusBuilder::async_io_unix_stream(client)
                .server(guid)
                .expect("server")
                .p2p()
                .serve_at("/org/freedesktop/DBus", Greeter)
                .expect("greeter")
                .serve_at("/org/freedesktop/Notifications", Silent)
                .expect("service")
                .build()
                .expect("bus");
            thread::park();
        });
        Self {
            path,
            guid: announced,
            _folder: folder,
        }
    }

    fn address(&self) -> String {
        address_of(&self.path, &self.guid)
    }
}

fn address_of(path: &Path, guid: &str) -> String {
    format!("unix:path={},guid={guid}", path.display())
}

fn dead_address() -> String {
    address_of(Path::new("/nowhere/bus"), Guid::generate().as_ref())
}

#[test]
fn the_first_of_two_addresses_connects() {
    let bus = Bus::start();
    let addresses = format!("{};{}", bus.address(), dead_address());

    assert!(connect_to_first(&addresses, LONG).is_ok());
}

#[test]
fn an_address_that_does_not_answer_gives_way_to_the_next() {
    let bus = Bus::start();
    let addresses = format!("{};{};", dead_address(), bus.address());

    assert!(connect_to_first(&addresses, LONG).is_ok());
}

#[test]
fn a_list_in_which_none_answers_fails() {
    assert!(connect_to_first(&dead_address(), LONG).is_err());
    assert!(connect_to_first("", LONG).is_err());
}

#[test]
fn a_service_that_never_answers_ends_the_call_at_the_limit() {
    let bus = Bus::start();
    let connection =
        connect_to_first(&bus.address(), Duration::from_millis(200)).expect("connected");
    let started = Instant::now();

    let answer = connection.call_method(
        None::<&str>,
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(),
    );

    assert!(answer.is_err());
    assert!(started.elapsed() < LONG);
}

#[test]
fn an_address_that_takes_the_connection_and_stays_silent_gives_way_to_the_next() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("silent");
    let _silent = UnixListener::bind(&path).expect("listener");
    let silent = address_of(&path, Guid::generate().as_ref());
    let bus = Bus::start();
    let limit = Duration::from_secs(1);
    let started = Instant::now();

    assert!(connect_to_first(&silent, limit).is_err());
    assert!(connect_to_first(&format!("{silent};{}", bus.address()), limit).is_ok());

    assert!(started.elapsed() < LONG);
}
