// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

/// Cut from `codex debug models` of 0.177, with one hidden and two entries
/// that cannot be used.
const CODEX_OUTPUT: &str = r#"{"models":[
  {"slug":"m-1","display_name":"M One","description":"text","default_reasoning_level":"low",
   "supported_reasoning_levels":[{"effort":"low","description":"d"},{"effort":"ultra","description":"d"}],
   "visibility":"list","priority":1},
  {"slug":"m-hidden","display_name":"Hidden","visibility":"hide","supported_reasoning_levels":[]},
  {"slug":7},
  {"slug":"-m bad","visibility":"list"},
  {"slug":"m-2","visibility":"list","default_reasoning_level":"gone","supported_reasoning_levels":[]}
]}"#;

/// The columns of `pi --list-models` of 1.10.
const PI_OUTPUT: &str = "\
provider    model              context  max-out  thinking  images
anthropic   claude-x           200K     64K      yes       yes
openrouter  vendor/name:free   128K     8K       no        no
";

const PI_WITHOUT_MODELS: &str = "No models available. Use /login to log into a provider via OAuth or API key. See:\n  /docs/providers.md\n";

fn read(program: ModelListProgram, stdout: &str) -> Result<Vec<ListedModel>, ModelListFailure> {
    read_models(
        program,
        &ListOutput {
            is_success: true,
            stdout,
            stderr: "",
        },
    )
}

fn names(program: ModelListProgram, stdout: &str) -> Vec<String> {
    read(program, stdout)
        .expect("models")
        .into_iter()
        .map(|model| model.name)
        .collect()
}

#[test]
fn codex_gives_its_visible_models_with_their_levels() {
    let models = read(ModelListProgram::Codex, CODEX_OUTPUT).expect("models");

    assert_eq!(
        models,
        [
            ListedModel {
                name: "m-1".to_owned(),
                label: Some("M One".to_owned()),
                levels: vec!["low".to_owned(), "ultra".to_owned()],
                default_level: Some("low".to_owned()),
            },
            named("m-2"),
        ]
    );
}

#[test]
fn opencode_gives_one_name_per_line() {
    assert_eq!(
        names(
            ModelListProgram::Opencode,
            "opencode/a-free\nmine/local model\nmine/b\nmine/b\nnot a model\n"
        ),
        ["opencode/a-free", "mine/b"]
    );
}

#[test]
fn agy_gives_a_name_with_its_label() {
    let models = read(
        ModelListProgram::Antigravity,
        "Models:\nModels\nmodel-a (Model A (High))\nmodel-b\nSome other text\n",
    )
    .expect("models");

    assert_eq!(models.len(), 2);
    assert_eq!(models[0].name, "model-a");
    assert_eq!(models[0].label.as_deref(), Some("Model A (High)"));
    assert_eq!(models[1], named("model-b"));
}

#[test]
fn pi_gives_the_provider_and_the_model_of_each_row() {
    assert_eq!(
        names(ModelListProgram::Pi, PI_OUTPUT),
        ["anthropic/claude-x", "openrouter/vendor/name:free"]
    );
}

#[test]
fn an_output_without_a_model_says_why() {
    for (program, stdout, failure) in [
        (
            ModelListProgram::Pi,
            PI_WITHOUT_MODELS,
            ModelListFailure::NoModels,
        ),
        (ModelListProgram::Opencode, "", ModelListFailure::NoModels),
        (
            ModelListProgram::Codex,
            r#"{"models":[]}"#,
            ModelListFailure::NoModels,
        ),
        (
            ModelListProgram::Codex,
            r#"{"models":[{"slug":7}]}"#,
            ModelListFailure::Unreadable,
        ),
        (
            ModelListProgram::Codex,
            "not json",
            ModelListFailure::Unreadable,
        ),
        (
            ModelListProgram::Opencode,
            "some new format",
            ModelListFailure::Unreadable,
        ),
        (
            ModelListProgram::Antigravity,
            "Please sign in to continue.",
            ModelListFailure::NotSignedIn,
        ),
    ] {
        assert_eq!(read(program, stdout), Err(failure), "{program:?} {stdout}");
    }
}

#[test]
fn a_program_that_ends_with_an_error_gives_its_known_reason() {
    for (program, stderr, failure) in [
        (
            ModelListProgram::Antigravity,
            "Error: Please sign in",
            ModelListFailure::NotSignedIn,
        ),
        (
            ModelListProgram::Opencode,
            "TypeError: fetch failed",
            ModelListFailure::NoConnection,
        ),
        (
            ModelListProgram::Pi,
            "something else",
            ModelListFailure::EndedWithError,
        ),
    ] {
        let output = ListOutput {
            is_success: false,
            stdout: "p/m",
            stderr,
        };
        assert_eq!(read_models(program, &output), Err(failure), "{stderr}");
    }
}

#[test]
fn a_model_list_wins_over_a_warning_about_the_connection() {
    let output = ListOutput {
        is_success: true,
        stdout: "p/m\n",
        stderr: "warning: fetch failed, using the stored list",
    };

    let models = read_models(ModelListProgram::Opencode, &output).expect("models");

    assert_eq!(models, [named("p/m")]);
}
