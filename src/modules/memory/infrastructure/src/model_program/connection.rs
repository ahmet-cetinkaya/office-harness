// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::client::conn::http1::handshake;
use hyper::header::{ACCEPT, CONTENT_TYPE, HOST};
use hyper::{Method, Request, StatusCode};
use hyper_util::rt::TokioIo;
use memory_domain::{ModelAddress, Reach, ReachFault};
use serde_json::Value;
use thiserror::Error;
use tokio::net::TcpStream;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

/// A connection that does not open in this time is given up (0120/FR-007).
const CONNECT_LIMIT: Duration = Duration::from_secs(2);
const ANSWER_MAX_BYTES: usize = 16 * 1024 * 1024;
const JSON: &str = "application/json";

/// The addresses of a host and a port. It can block.
pub type Resolver = Arc<dyn Fn(&str, u16) -> io::Result<Vec<SocketAddr>> + Send + Sync>;

/// The resolver of the operating system.
#[must_use]
pub fn system_resolver() -> Resolver {
    Arc::new(|host, port| (host, port).to_socket_addrs().map(Iterator::collect))
}

/// Why a model program gave nothing that the office can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ProgramFault {
    #[error("the address has no computer behind it")]
    Unresolved,
    #[error("the address is neither on this computer nor in a private network")]
    Public,
    /// The address reaches farther than the person confirmed.
    #[error("the address now reaches the private network and must be confirmed again")]
    ConfirmNeeded,
    #[error("no model program answers at the address")]
    Unreachable,
    #[error("the answer of the model program cannot be used")]
    Unusable,
}

impl From<ReachFault> for ProgramFault {
    fn from(fault: ReachFault) -> Self {
        match fault {
            ReachFault::Unresolved => Self::Unresolved,
            ReachFault::Public => Self::Public,
        }
    }
}

/// The host of an address after its look-up, checked for one connection.
struct CheckedHost {
    addresses: Vec<SocketAddr>,
    reach: Reach,
}

/// What a request got: its status, and its body as JSON when it is that.
pub(super) struct Answer {
    pub reach: Reach,
    pub is_ok: bool,
    pub body: Option<Value>,
}

/// Sends one request on its own connection. A drop of the future closes it.
pub(super) async fn ask(
    resolver: &Resolver,
    (address, confirmed): (&ModelAddress, Option<Reach>),
    path: &str,
    body: Option<&Value>,
) -> Result<Answer, ProgramFault> {
    let host = check_host(resolver, address).await?;
    if confirmed == Some(Reach::ThisComputer) && host.reach == Reach::PrivateNetwork {
        return Err(ProgramFault::ConfirmNeeded);
    }
    let stream = timeout(CONNECT_LIMIT, TcpStream::connect(&host.addresses[..]))
        .await
        .map_err(|_| ProgramFault::Unreachable)?
        .map_err(|_| ProgramFault::Unreachable)?;
    let request = request_to(address, path, body)?;
    let (status, bytes) = exchange(stream, request).await?;
    Ok(Answer {
        reach: host.reach,
        is_ok: status == StatusCode::OK,
        body: serde_json::from_slice(&bytes).ok(),
    })
}

/// Only these addresses are connected to, so a second look-up cannot give
/// another one.
async fn check_host(
    resolver: &Resolver,
    address: &ModelAddress,
) -> Result<CheckedHost, ProgramFault> {
    let (resolver, host, port) = (
        Arc::clone(resolver),
        address.host().to_owned(),
        address.port(),
    );
    let addresses = spawn_blocking(move || resolver(&host, port))
        .await
        .map_err(|_| ProgramFault::Unresolved)?
        .map_err(|_| ProgramFault::Unresolved)?;
    let ips: Vec<IpAddr> = addresses.iter().map(SocketAddr::ip).collect();
    Ok(CheckedHost {
        reach: Reach::of(&ips)?,
        addresses,
    })
}

fn request_to(
    address: &ModelAddress,
    path: &str,
    body: Option<&Value>,
) -> Result<Request<Full<Bytes>>, ProgramFault> {
    let method = body.map_or(Method::GET, |_| Method::POST);
    let bytes = body.map_or_else(Bytes::new, |body| Bytes::from(body.to_string()));
    Request::builder()
        .method(method)
        .uri(address.path_of(path))
        .header(HOST, address.authority())
        .header(ACCEPT, JSON)
        .header(CONTENT_TYPE, JSON)
        .body(Full::new(bytes))
        // The address passed its own rules, so this does not happen.
        .map_err(|_| ProgramFault::Unreachable)
}

async fn exchange(
    stream: TcpStream,
    request: Request<Full<Bytes>>,
) -> Result<(StatusCode, Bytes), ProgramFault> {
    let (mut sender, connection) = handshake(TokioIo::new(stream))
        .await
        .map_err(|_| ProgramFault::Unreachable)?;
    let mut answer = pin!(async move {
        let response = sender
            .send_request(request)
            .await
            .map_err(|_| ProgramFault::Unreachable)?;
        let status = response.status();
        let body = Limited::new(response.into_body(), ANSWER_MAX_BYTES)
            .collect()
            .await
            .map_err(|_| ProgramFault::Unusable)?;
        Ok((status, body.to_bytes()))
    });
    tokio::select! {
        answer = &mut answer => answer,
        // The program closed the connection; what it sent is still to be read.
        _ = connection => answer.await,
    }
}
