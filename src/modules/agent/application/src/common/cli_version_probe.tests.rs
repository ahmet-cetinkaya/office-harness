// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use super::*;

/// Gives one answer to every run and keeps the runs.
struct FixedRunner {
    answer: StatusRunResult,
    runs: Mutex<Vec<StatusRun>>,
}

impl StatusCommandRunner for FixedRunner {
    fn run(&self, run: &StatusRun) -> StatusRunResult {
        self.runs.lock().expect("runs").push(run.clone());
        self.answer.clone()
    }
}

fn probe_with(answer: StatusRunResult) -> (CliVersionProbe, Arc<FixedRunner>) {
    let runner = Arc::new(FixedRunner {
        answer,
        runs: Mutex::default(),
    });
    (CliVersionProbe::new(runner.clone()), runner)
}

fn ended(output: &str) -> StatusRunResult {
    StatusRunResult::Ended {
        exit_code: Some(0),
        output: output.to_owned(),
    }
}

fn version_of(answer: StatusRunResult) -> ProbedVersion {
    let (probe, _) = probe_with(answer);
    probe.version("pi", Path::new("/work"), &OfficeAdditions::default())
}

#[test]
fn the_probe_runs_version_with_no_key_variables_and_a_five_second_timeout() {
    let (probe, runner) = probe_with(ended("1.9.1"));

    let found = probe.version("pi", Path::new("/work"), &OfficeAdditions::default());

    assert_eq!(found, ProbedVersion::Found(CliVersion::new(1, 9, 1)));
    let runs = runner.runs.lock().expect("runs");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].program, "pi");
    assert_eq!(runs[0].arguments, ["--version"]);
    assert_eq!(runs[0].working_folder, Path::new("/work"));
    assert!(runs[0].key_variables.is_empty(), "no key variable skips it");
    assert_eq!(runs[0].timeout, Duration::from_secs(5));
}

#[test]
fn a_probe_is_never_cached() {
    let (probe, runner) = probe_with(ended("1.9.1"));

    let answers: Vec<ProbedVersion> = (0..2)
        .map(|_| probe.version("pi", Path::new("/work"), &OfficeAdditions::default()))
        .collect();

    assert_eq!(answers.len(), 2);
    assert_eq!(runner.runs.lock().expect("runs").len(), 2);
}

#[test]
fn a_pre_release_suffix_is_kept_apart_from_the_release() {
    assert_eq!(
        version_of(ended("codex-cli 0.166.0-alpha.2")),
        ProbedVersion::FoundPreRelease(CliVersion::new(0, 166, 0), "-alpha.2".to_owned())
    );
}

#[test]
fn each_end_of_the_run_maps_to_one_answer() {
    assert_eq!(
        version_of(ended("pi 1.6.1\n")),
        ProbedVersion::Found(CliVersion::new(1, 6, 1))
    );
    assert_eq!(
        version_of(ended("no number here")),
        ProbedVersion::NoVersion("no number here".to_owned())
    );
    assert_eq!(
        version_of(StatusRunResult::TimedOut),
        ProbedVersion::TimedOut
    );
    assert_eq!(
        version_of(StatusRunResult::CouldNotRun("not found".to_owned())),
        ProbedVersion::NoVersion("not found".to_owned())
    );
    assert!(matches!(
        version_of(StatusRunResult::Skipped),
        ProbedVersion::NoVersion(_)
    ));
    assert_eq!(
        version_of(StatusRunResult::UnsafeBatch),
        ProbedVersion::NoVersion(UNSAFE_BATCH_TEXT.to_owned())
    );
}
