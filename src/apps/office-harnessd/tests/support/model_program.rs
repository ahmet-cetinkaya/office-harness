// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A model program for the tests of the search by meaning (0120). Its model
//! knows ten things, each under two words, so the nearest entry is known.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio::time::sleep;

/// The word of a query and the word of an entry for the same thing.
pub const THINGS: [(&str, &str); 10] = [
    ("automobile", "car"),
    ("physician", "doctor"),
    ("purchase", "invoice"),
    ("dwelling", "house"),
    ("canine", "dog"),
    ("feline", "cat"),
    ("vessel", "ship"),
    ("beverage", "coffee"),
    ("infant", "baby"),
    ("forest", "tree"),
];
pub const MODEL: &str = "embeddinggemma-2:270m";
pub const OTHER_MODEL: &str = "bge-m3";
/// A text with this word gets no numbers that place it.
pub const UNREADABLE: &str = "unreadable";

pub const SLOW: Duration = Duration::from_secs(1);

/// How the program behaves now.
#[derive(Debug, Clone)]
pub struct Behavior {
    pub digest: Option<&'static str>,
    /// The time for each request for vectors.
    pub delay: Duration,
    /// The time that the next request needs before to load the model.
    pub load: Duration,
    pub offers_models: bool,
    /// A request with this word in a text takes `SLOW` longer.
    pub slow_word: Option<&'static str>,
    /// How many more numbers each vector has.
    pub extra_numbers: usize,
}

#[derive(Default)]
struct Kept {
    behavior: Behavior,
    asked_for_models: usize,
    texts: Vec<String>,
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            digest: Some("first"),
            delay: Duration::ZERO,
            load: Duration::ZERO,
            offers_models: true,
            slow_word: None,
            extra_numbers: 0,
        }
    }
}

type Shared = Arc<Mutex<Kept>>;

pub struct FakeModelProgram {
    pub address: String,
    kept: Shared,
    server: JoinHandle<()>,
}

impl FakeModelProgram {
    pub async fn open() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        Self::on(listener)
    }

    fn on(listener: TcpListener) -> Self {
        let address = format!("http://{}", listener.local_addr().expect("address"));
        let kept = Shared::default();
        let router = Router::new()
            .route("/api/tags", get(models))
            .route("/v1/embeddings", post(embeddings))
            .with_state(Arc::clone(&kept));
        let server = tokio::spawn(async move {
            axum::serve(listener, router).await.expect("server");
        });
        Self {
            address,
            kept,
            server,
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut Behavior)) {
        change(&mut self.kept.lock().expect("kept").behavior);
    }

    /// Every text that came for a vector.
    pub fn texts(&self) -> Vec<String> {
        self.kept.lock().expect("kept").texts.clone()
    }

    /// Every request, those for the models too.
    pub fn requests(&self) -> usize {
        let kept = self.kept.lock().expect("kept");
        kept.asked_for_models + kept.texts.len()
    }

    pub fn has_text_with(&self, words: &str) -> bool {
        self.texts().iter().any(|text| text.contains(words))
    }

    pub fn stop(&self) {
        self.server.abort();
    }

    /// Runs again at the same address.
    pub async fn start_again(&mut self) {
        let at = self.address.strip_prefix("http://").expect("scheme");
        let listener = loop {
            // The aborted server gives its port up a moment later.
            match TcpListener::bind(at).await {
                Ok(listener) => break listener,
                Err(_) => sleep(Duration::from_millis(10)).await,
            }
        };
        *self = Self::on(listener);
    }
}

async fn models(State(kept): State<Shared>) -> Json<Value> {
    let mut kept = kept.lock().expect("kept");
    kept.asked_for_models += 1;
    let named = |name: &str| {
        json!({"name": name, "size": 319_000_000, "digest": kept.behavior.digest,
               "capabilities": ["embedding"]})
    };
    let offered = if kept.behavior.offers_models {
        vec![named(MODEL), named(OTHER_MODEL)]
    } else {
        Vec::new()
    };
    let chat = json!({"name": "chat", "capabilities": ["completion"]});
    let models: Vec<Value> = offered.into_iter().chain([chat]).collect();
    Json(json!({"models": models}))
}

async fn embeddings(
    State(kept): State<Shared>,
    Json(request): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let texts: Vec<String> = request["input"]
        .as_array()
        .expect("input")
        .iter()
        .map(|text| text.as_str().expect("text").to_owned())
        .collect();
    let behavior = {
        let mut kept = kept.lock().expect("kept");
        kept.texts.extend(texts.iter().cloned());
        kept.behavior.clone()
    };
    let is_slow = behavior
        .slow_word
        .is_some_and(|word| texts.iter().any(|text| text.contains(word)));
    let slow = if is_slow { SLOW } else { Duration::ZERO };
    sleep(behavior.load + behavior.delay + slow).await;
    // Only a request that lives to its end leaves the model loaded.
    kept.lock().expect("kept").behavior.load = Duration::ZERO;
    if texts.iter().any(|text| text.contains(UNREADABLE)) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "too long"})));
    }
    let rows: Vec<Value> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| json!({"index": index, "embedding": numbers_of(text, behavior.extra_numbers)}))
        .collect();
    (StatusCode::OK, Json(json!({"data": rows})))
}

/// One number for each thing, and one that is the same for every text.
fn numbers_of(text: &str, extra: usize) -> Vec<f64> {
    let knows = |word: &str| text.split_whitespace().any(|found| found == word);
    THINGS
        .iter()
        .map(|(asked, kept)| f64::from(u8::from(knows(asked) || knows(kept))))
        .chain(std::iter::repeat_n(0.1, 1 + extra))
        .collect()
}
