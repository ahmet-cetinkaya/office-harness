// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

#[test]
fn each_family_gets_the_words_of_its_maker() {
    let query = Query::parse("free port").expect("query");
    for (model, asked, kept) in [
        (
            "embeddinggemma-2:270m",
            "task: search result | query: free port",
            "title: Port | text: 8080",
        ),
        (
            "text-embedding-nomic-embed-text-v1.5",
            "search_query: free port",
            "search_document: Port\n8080",
        ),
        (
            "hf.co/Qwen/Qwen3-Embedding-0.6B-GGUF:Q8_0",
            "Instruct: Given a search query, retrieve relevant notes\nQuery: free port",
            "Port\n8080",
        ),
        (
            "ai/mxbai-embed-large",
            "Represent this sentence for searching relevant passages: free port",
            "Port\n8080",
        ),
        ("bge-m3", "free port", "Port\n8080"),
        ("my-embeddinggemma", "free port", "Port\n8080"),
    ] {
        assert_eq!(query_text(model, &query), asked, "{model}");
        assert_eq!(entry_text(model, "Port", "8080"), kept, "{model}");
    }
}
