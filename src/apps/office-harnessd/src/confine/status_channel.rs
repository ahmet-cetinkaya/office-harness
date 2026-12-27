// SPDX-License-Identifier: AGPL-3.0-or-later

//! The channel on which the shim tells the server how a session started
//! (0080 D5, FR-005). A file in the data folder could be written by any
//! process of the user, so the status travels on a socket instead, and the
//! server takes it only from a connection whose peer is the session's own
//! first process, which the server started itself. No other process can
//! make a session read as hidden.

use std::io::{self, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const POLL: Duration = Duration::from_millis(20);
/// How often the server looks for a status that did not come in time.
const LATE_POLL: Duration = Duration::from_millis(250);
/// A status is one short word; more is not a status.
const LONGEST_STATUS: u64 = 64;
const BIND_ATTEMPTS: u32 = 3;
/// How long a sender waits for the server to read its status; the server
/// waits as long for it.
const SERVER_READ_WAIT: Duration = Duration::from_secs(5);

/// The start of the folder of a socket file, made new for each start with
/// mode 0700; a folder that is already there is refused, not reused. It is
/// short, as a socket path must fit in 104 bytes on macOS, which a path in
/// the data folder does not (L4).
#[cfg(not(target_os = "linux"))]
const SOCKET_FOLDER_PREFIX: &str = "/tmp/office-";
#[cfg(not(target_os = "linux"))]
const SOCKET_FILE: &str = "s";
#[cfg(not(target_os = "linux"))]
const OWNER_ONLY_FOLDER: u32 = 0o700;
#[cfg(not(target_os = "linux"))]
const OWNER_ONLY_FILE: u32 = 0o600;

/// The listening end of one session start. On Linux it has a name in the
/// abstract socket space, so it has no file and no path length limit; on
/// other systems it is a socket file of mode 0600 in a folder of its own.
/// The peer check holds on both: a process that reaches the socket is not
/// taken unless it is the session's first process.
#[derive(Debug)]
pub struct StatusListener {
    listener: UnixListener,
    address: String,
    #[cfg(not(target_os = "linux"))]
    folder: std::path::PathBuf,
}

impl StatusListener {
    /// Binds a listener under a short name that no earlier start used. The
    /// name need not be secret: the peer check is what holds.
    ///
    /// # Errors
    /// The error of the last bind when no name could be bound.
    pub fn bind() -> io::Result<Self> {
        let mut last_error = io::Error::from(ErrorKind::AddrInUse);
        for attempt in 0..BIND_ATTEMPTS {
            let name = format!("c-{:x}-{attempt}", unique_number());
            match Self::bind_named(&name) {
                Ok(listener) => return Ok(listener),
                Err(error) => last_error = error,
            }
        }
        Err(last_error)
    }

    #[cfg(target_os = "linux")]
    fn bind_named(name: &str) -> io::Result<Self> {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::SocketAddr;

        let address = SocketAddr::from_abstract_name(name.as_bytes())?;
        let listener = UnixListener::bind_addr(&address)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            address: format!("{ABSTRACT_PREFIX}{name}"),
        })
    }

    #[cfg(not(target_os = "linux"))]
    fn bind_named(name: &str) -> io::Result<Self> {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

        let folder = std::path::PathBuf::from(format!("{SOCKET_FOLDER_PREFIX}{name}"));
        std::fs::DirBuilder::new()
            .mode(OWNER_ONLY_FOLDER)
            .create(&folder)?;
        let path = folder.join(SOCKET_FILE);
        let bound = UnixListener::bind(&path).and_then(|listener| {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(OWNER_ONLY_FILE))?;
            listener.set_nonblocking(true)?;
            Ok(listener)
        });
        match bound {
            Ok(listener) => Ok(Self {
                listener,
                address: path.to_string_lossy().into_owned(),
                folder,
            }),
            Err(error) => {
                remove_socket_folder(&folder);
                Err(error)
            }
        }
    }

    /// The address that the shim gets on its command line.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The status that `sender` sent within `wait`, or an empty text. A
    /// connection of any other process is dropped unread.
    #[must_use]
    pub fn receive(&self, sender: u32, wait: Duration) -> String {
        let deadline = Instant::now() + wait;
        self.accept_from(sender, POLL, || Instant::now() < deadline)
            .map_or_else(String::new, |stream| read_status(stream, deadline))
    }

    /// The status that `sender` sent late, or an empty text once `sender_runs`
    /// says no.
    #[must_use]
    pub fn receive_late(&self, sender: u32, sender_runs: impl Fn() -> bool) -> String {
        self.accept_from(sender, LATE_POLL, sender_runs)
            .map_or_else(String::new, |stream| {
                read_status(stream, Instant::now() + SERVER_READ_WAIT)
            })
    }

    fn accept_from(
        &self,
        sender: u32,
        poll: Duration,
        goes_on: impl Fn() -> bool,
    ) -> Option<UnixStream> {
        loop {
            match self.listener.accept() {
                Ok((stream, _)) if peer_process(&stream) == Some(sender) => return Some(stream),
                Ok(_) => {}
                Err(_) => thread::sleep(poll),
            }
            if !goes_on() {
                return None;
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
impl Drop for StatusListener {
    fn drop(&mut self) {
        remove_socket_folder(&self.folder);
    }
}

#[cfg(not(target_os = "linux"))]
fn remove_socket_folder(folder: &std::path::Path) {
    let _ = std::fs::remove_file(folder.join(SOCKET_FILE));
    let _ = std::fs::remove_dir(folder);
}

/// Sends the status to the server at the address of the shim's command
/// line. Only the process that the server started may tell it, so a step
/// of the shim that the server did not start never calls this.
pub fn tell(address: Option<&std::ffi::OsString>, status: &str) {
    if let Some(address) = address.and_then(|address| address.to_str()) {
        send(address, status);
    }
}

/// Sends the status to the server; the session starts anyway when the
/// server cannot be told (A2), and the server then reads no status.
///
/// The sender keeps its end open until the server closes the connection:
/// macOS names the peer process of a connection only while the peer is
/// still connected, so a sender that closed at once would never be taken.
pub fn send(address: &str, status: &str) {
    let Ok(mut stream) = connect(address) else {
        return;
    };
    if writeln!(stream, "{status}").is_err() || stream.shutdown(Shutdown::Write).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(SERVER_READ_WAIT));
    let _ = stream.read(&mut [0_u8; 1]);
}

#[cfg(target_os = "linux")]
const ABSTRACT_PREFIX: &str = "@";

#[cfg(target_os = "linux")]
fn connect(address: &str) -> io::Result<UnixStream> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::SocketAddr;

    let Some(name) = address.strip_prefix(ABSTRACT_PREFIX) else {
        return UnixStream::connect(address);
    };
    UnixStream::connect_addr(&SocketAddr::from_abstract_name(name.as_bytes())?)
}

#[cfg(not(target_os = "linux"))]
fn connect(address: &str) -> io::Result<UnixStream> {
    UnixStream::connect(address)
}

/// The process at the other end, as the kernel saw it connect.
#[cfg(target_os = "linux")]
fn peer_process(stream: &UnixStream) -> Option<u32> {
    use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};

    let credentials = getsockopt(stream, PeerCredentials).ok()?;
    u32::try_from(credentials.pid()).ok()
}

#[cfg(target_os = "macos")]
fn peer_process(stream: &UnixStream) -> Option<u32> {
    use nix::sys::socket::{getsockopt, sockopt::LocalPeerPid};

    u32::try_from(getsockopt(stream, LocalPeerPid).ok()?).ok()
}

/// Systems without a shim never start one, so no peer is ever the sender.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn peer_process(_stream: &UnixStream) -> Option<u32> {
    None
}

fn read_status(stream: UnixStream, deadline: Instant) -> String {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if stream.set_nonblocking(false).is_err()
        || stream.set_read_timeout(Some(remaining.max(POLL))).is_err()
    {
        return String::new();
    }
    let mut text = String::new();
    let _ = stream.take(LONGEST_STATUS).read_to_string(&mut text);
    text.trim().to_owned()
}

fn unique_number() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos())
}

#[cfg(test)]
#[path = "status_channel.tests.rs"]
mod tests;
