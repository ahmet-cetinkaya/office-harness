// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The client of a model program against small servers on this computer
//! (0120/FR-002, FR-003, FR-007).

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use memory_domain::{ModelAddress, ModelProgram, Reach};
use memory_infrastructure::model_program::{
    ModelProgramClient, ProgramFault, Resolver, VectorRequest, system_resolver,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Answers each request with what `answer` makes of its first line, and keeps
/// the requests.
struct Server {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Server {
    async fn open(answer: fn(&str) -> String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let requests: Arc<Mutex<Vec<String>>> = Arc::default();
        let kept = Arc::clone(&requests);
        tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.expect("connection");
                let request = whole_request(&mut stream).await;
                let first_line = request.lines().next().unwrap_or_default().to_owned();
                kept.lock().expect("requests").push(request);
                // The client can be gone already.
                let _ = stream.write_all(answer(&first_line).as_bytes()).await;
            }
        });
        Self { address, requests }
    }

    fn model_address(&self) -> ModelAddress {
        ModelAddress::parse(&self.address.to_string()).expect("address")
    }

    fn count(&self) -> usize {
        self.requests.lock().expect("requests").len()
    }
}

/// The head and as many bytes of the body as it names.
async fn whole_request(stream: &mut TcpStream) -> String {
    let mut request = String::new();
    loop {
        let mut bytes = [0; 4096];
        let length = stream.read(&mut bytes).await.expect("request");
        request.push_str(&String::from_utf8_lossy(&bytes[..length]));
        let Some((head, body)) = request.split_once("\r\n\r\n") else {
            continue;
        };
        let wanted = head
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .map_or(0, |length| length.parse().expect("length"));
        if body.len() >= wanted {
            return request;
        }
    }
}

fn json_answer(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn not_found() -> String {
    "HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\n\r\n{}".to_owned()
}

fn resolver_to(addresses: Vec<SocketAddr>) -> Resolver {
    Arc::new(move |_, _| Ok(addresses.clone()))
}

fn client() -> ModelProgramClient {
    ModelProgramClient::new(system_resolver())
}

#[tokio::test]
async fn each_program_is_known_by_its_answers() {
    let ollama = Server::open(|line| match line {
        "GET /api/tags HTTP/1.1" => json_answer(r#"{"models": [{"name": "old"}]}"#),
        "POST /api/show HTTP/1.1" => json_answer(r#"{"capabilities": ["embedding"]}"#),
        _ => not_found(),
    })
    .await;
    let studio = Server::open(|line| match line {
        "GET /api/tags HTTP/1.1" => json_answer(r#"{"error": "Unexpected endpoint"}"#),
        "GET /api/v1/models HTTP/1.1" => {
            json_answer(r#"{"models": [{"type": "embedding", "key": "near"}]}"#)
        }
        _ => not_found(),
    })
    .await;
    let other = Server::open(|line| match line {
        "GET /v1/models HTTP/1.1" => json_answer(r#"{"data": [{"id": "bge"}]}"#),
        _ => not_found(),
    })
    .await;
    for (server, program, model) in [
        (&ollama, ModelProgram::Ollama, "old"),
        (&studio, ModelProgram::LmStudio, "near"),
        (&other, ModelProgram::Other, "bge"),
    ] {
        let offer = client()
            .offer(&server.model_address(), None)
            .await
            .expect("offer");
        assert_eq!((offer.program, offer.reach), (program, Reach::ThisComputer));
        assert_eq!(offer.models.len(), 1);
        assert_eq!(offer.models[0].name, model);
    }
    let nothing = Server::open(|_| not_found()).await;
    let fault = client().offer(&nothing.model_address(), None).await;
    assert_eq!(fault, Err(ProgramFault::Unreachable));
}

#[tokio::test]
async fn a_redirect_is_not_followed() {
    static TARGET: Mutex<String> = Mutex::new(String::new());
    let target = Server::open(|_| json_answer(r#"{"models": []}"#)).await;
    *TARGET.lock().expect("target") = target.address.to_string();
    let first = Server::open(|_| {
        let target = TARGET.lock().expect("target");
        format!("HTTP/1.1 307 Temporary Redirect\r\nlocation: http://{target}/\r\ncontent-length: 0\r\n\r\n")
    })
    .await;
    let fault = client().offer(&first.model_address(), None).await;
    assert_eq!(fault, Err(ProgramFault::Unreachable));
    assert_eq!((first.count(), target.count()), (3, 0));
}

#[tokio::test]
async fn a_name_with_a_public_address_gets_no_connection() {
    let server = Server::open(|_| json_answer(r#"{"models": []}"#)).await;
    let public: SocketAddr = "8.8.8.8:80".parse().expect("address");
    for (addresses, fault) in [
        (vec![server.address, public], ProgramFault::Public),
        (vec![public, server.address], ProgramFault::Public),
        (vec![], ProgramFault::Unresolved),
    ] {
        let client = ModelProgramClient::new(resolver_to(addresses));
        let address = ModelAddress::parse("http://models.lan").expect("address");
        assert_eq!(client.offer(&address, None).await, Err(fault));
    }
    let failing: Resolver = Arc::new(|_, _| Err(io::Error::other("no such host")));
    let address = ModelAddress::parse("http://models.lan").expect("address");
    let fault = ModelProgramClient::new(failing).offer(&address, None).await;
    assert_eq!(fault, Err(ProgramFault::Unresolved));
    assert_eq!(server.count(), 0);
}

fn request<'request>(
    address: &'request ModelAddress,
    texts: &'request [String],
) -> VectorRequest<'request> {
    VectorRequest {
        address,
        confirmed: Reach::ThisComputer,
        model: "near",
        texts,
        kept_length: None,
    }
}

#[tokio::test]
async fn no_text_goes_farther_than_the_person_confirmed() {
    let server = Server::open(|_| json_answer("{}")).await;
    let private: SocketAddr = "192.168.1.20:80".parse().expect("address");
    let client = ModelProgramClient::new(resolver_to(vec![server.address, private]));
    let address = ModelAddress::parse("http://models.lan").expect("address");
    let texts = ["text".to_owned()];
    let fault = client.vectors(&request(&address, &texts)).await;
    assert_eq!(fault, Err(ProgramFault::ConfirmNeeded));
    assert_eq!(server.count(), 0);
}

#[tokio::test]
async fn the_texts_go_under_the_path_of_the_address() {
    let server = Server::open(|line| match line {
        "POST /api/v1/embeddings HTTP/1.1" => {
            json_answer(r#"{"data": [{"index": 0, "embedding": [1, 0]}]}"#)
        }
        _ => not_found(),
    })
    .await;
    let address = ModelAddress::parse(&format!("http://{}/api/", server.address)).expect("address");
    let texts = ["a text".to_owned()];
    let vectors = client()
        .vectors(&request(&address, &texts))
        .await
        .expect("vectors");
    assert_eq!(vectors.len(), 1);
    let sent = server.requests.lock().expect("requests")[0].clone();
    assert!(
        sent.ends_with(r#"{"input":["a text"],"model":"near"}"#),
        "{sent}"
    );
    let host = format!("host: {}\r\n", server.address);
    assert!(sent.contains(&host), "{sent}");
}

#[tokio::test]
async fn an_answer_that_is_too_large_or_ends_early_is_not_used() {
    let server = Server::open(|line| {
        if line.contains("/large/") {
            json_answer(&" ".repeat(16 * 1024 * 1024 + 1))
        } else {
            "HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n{}".to_owned()
        }
    })
    .await;
    let texts = ["text".to_owned()];
    for path in ["large", "short"] {
        let address = ModelAddress::parse(&format!("{}/{path}", server.address)).expect("address");
        let fault = client().vectors(&request(&address, &texts)).await;
        assert_eq!(fault, Err(ProgramFault::Unusable), "{path}");
    }
}
