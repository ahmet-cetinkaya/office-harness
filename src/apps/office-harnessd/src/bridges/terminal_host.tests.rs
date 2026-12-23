// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use agent_infrastructure::services::HelperLaunch;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn only_the_last_pair_that_equals_the_added_one_goes() {
    let mut arguments = words("resume abc -c own=1 -c office=2");

    remove_hook_arguments(&mut arguments, &words("-c office=2"));

    assert_eq!(arguments, words("resume abc -c own=1"));
}

#[test]
fn a_pair_of_the_person_that_looks_the_same_stays_when_the_office_pair_is_last() {
    let mut arguments = words("-c office=2 resume abc -c office=2");

    remove_hook_arguments(&mut arguments, &words("-c office=2"));

    assert_eq!(arguments, words("-c office=2 resume abc"));
}

#[test]
fn nothing_goes_when_the_added_arguments_are_not_there_or_empty() {
    let mut arguments = words("-c own=1");

    remove_hook_arguments(&mut arguments, &words("-c office=2"));
    remove_hook_arguments(&mut arguments, &[]);

    assert_eq!(arguments, words("-c own=1"));
}

mod spawn_hooks_of_a_start {
    use std::path::PathBuf;

    use access_application::common::errors::AccessError;
    use access_application::common::interfaces::HookSecretStore;
    use access_domain::value_objects::OfficeToken;
    use access_infrastructure::services::MemoryHookSecretStore;
    use agent_application::common::errors::PortError;
    use agent_application::common::hook_options_gate::StatusOptionsOffer;
    use agent_application::common::interfaces::SettingsStore;
    use agent_domain::value_objects::{SessionId, Settings};
    use kernel::AgentId;

    use super::*;
    use crate::bridges::StatusHookFiles;

    const OPTION_VALUE: &str = "hooks={}";

    struct DefaultSettings;

    impl SettingsStore for DefaultSettings {
        fn load(&self) -> Result<Settings, PortError> {
            Ok(Settings::default())
        }

        fn save(&self, _settings: &Settings) -> Result<(), PortError> {
            Ok(())
        }
    }

    /// A store that can make no secret.
    struct NoSecrets;

    impl HookSecretStore for NoSecrets {
        fn issue(&self, _agent_id: AgentId, _session: &str) -> Result<OfficeToken, AccessError> {
            Err(AccessError::Randomness("none".to_owned()))
        }

        fn authorize(&self, _session: &str, _presented: &str) -> Option<AgentId> {
            None
        }

        fn revoke_session(&self, _session: &str) {}

        fn revoke_agent(&self, _agent_id: AgentId) {}
    }

    fn launch(folder: &tempfile::TempDir) -> StatusHookLaunch {
        launch_with(
            folder,
            Arc::new(MemoryHookSecretStore::new().expect("store")),
        )
    }

    fn launch_with(
        folder: &tempfile::TempDir,
        secrets: Arc<dyn HookSecretStore>,
    ) -> StatusHookLaunch {
        let config = crate::config::Config::at(folder.path().join("office"));
        let log = crate::bootstrap::open_log(&config).expect("log");
        StatusHookLaunch::new(
            StatusHookFiles::new(
                folder.path().join("hooks"),
                log.clone(),
                HelperLaunch::unhidden_for_tests(),
            ),
            secrets,
            Arc::new(DefaultSettings),
            log,
            StatusOptionsOffer::Value(OPTION_VALUE.to_owned()),
        )
    }

    fn start(arguments: &[&str], style: StatusHookStyle) -> StartTerminal {
        StartTerminal {
            agent_id: AgentId::from_u128(1),
            session_id: SessionId::generate(),
            program: "codex".to_owned(),
            arguments: words(&arguments.join(" ")),
            working_folder: PathBuf::new(),
            environment: vec![("PERSON".to_owned(), "1".to_owned())],
            typed_input: None,
            hook_style: style,
            hook_note: Some(NOTE_FIRST_REPORT.to_owned()),
            session_note: None,
            without_terminal_interface: false,
            works_outside_session: false,
            reports_program_status: false,
            sign_in: agent_application::common::models::SignIn::default(),
        }
    }

    #[test]
    fn a_run_options_start_gets_the_secret_the_address_and_counted_helper_asks() {
        let folder = tempfile::tempdir().expect("folder");
        let launch = launch(&folder);
        launch.set_port(4321);

        let hooks = spawn_hooks(
            &launch,
            &start(
                &["resume", "abc", "-c", OPTION_VALUE],
                StatusHookStyle::RunOptions,
            ),
        );

        assert_eq!(hooks.arguments, words("resume abc -c hooks={}"));
        let added: Vec<&str> = hooks.environment[1..]
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(
            added,
            ["OFFICE_HARNESS_HOOK_SECRET", "OFFICE_HARNESS_HOOK_URL"]
        );
        assert_eq!(
            hooks.channel,
            StatusChannel::Hooks {
                helper_asks: HelperAsks::Counted
            }
        );
    }

    #[test]
    fn a_failed_activation_drops_exactly_the_pair_of_the_office_and_says_why() {
        let folder = tempfile::tempdir().expect("folder");
        // No listener is bound, so no secret can be made for the address.
        let launch = launch(&folder);

        let hooks = spawn_hooks(
            &launch,
            &start(
                &["-c", OPTION_VALUE, "resume", "abc", "-c", OPTION_VALUE],
                StatusHookStyle::RunOptions,
            ),
        );

        assert_eq!(hooks.arguments, words("-c hooks={} resume abc"));
        assert_eq!(hooks.environment, [("PERSON".to_owned(), "1".to_owned())]);
        assert_eq!(
            hooks.reason.as_deref(),
            Some("the office was not listening yet")
        );
        assert_eq!(hooks.channel, StatusChannel::None);
    }

    #[test]
    fn a_secret_that_cannot_be_made_drops_exactly_the_pair_of_the_office_with_its_own_reason() {
        let folder = tempfile::tempdir().expect("folder");
        let launch = launch_with(&folder, Arc::new(NoSecrets));
        launch.set_port(4321);

        let hooks = spawn_hooks(
            &launch,
            &start(
                &["-c", OPTION_VALUE, "resume", "abc", "-c", OPTION_VALUE],
                StatusHookStyle::RunOptions,
            ),
        );

        assert_eq!(hooks.arguments, words("-c hooks={} resume abc"));
        assert_eq!(hooks.environment, [("PERSON".to_owned(), "1".to_owned())]);
        assert_eq!(
            hooks.reason.as_deref(),
            Some("the session secret could not be made")
        );
        assert_eq!(hooks.channel, StatusChannel::None);
    }

    #[test]
    fn a_start_without_hooks_revokes_the_secret_of_the_earlier_run() {
        let folder = tempfile::tempdir().expect("folder");
        let secrets = Arc::new(MemoryHookSecretStore::new().expect("store"));
        let launch = launch_with(&folder, secrets.clone());
        launch.set_port(4321);
        let earlier = spawn_hooks(&launch, &start(&[], StatusHookStyle::RunOptions));
        let secret = earlier.environment[1].1.clone();
        let agent = AgentId::from_u128(1);
        let session = earlier.environment[2]
            .1
            .rsplit('/')
            .next()
            .expect("session");
        assert_eq!(secrets.authorize(session, &secret), Some(agent));

        spawn_hooks(&launch, &start(&[], StatusHookStyle::None));

        assert_eq!(secrets.authorize(session, &secret), None);
    }

    #[test]
    fn a_start_without_hook_arguments_changes_nothing() {
        let folder = tempfile::tempdir().expect("folder");
        let launch = launch(&folder);
        launch.set_port(4321);

        let hooks = spawn_hooks(&launch, &start(&["--model", "x"], StatusHookStyle::None));

        assert_eq!(hooks.arguments, words("--model x"));
        assert_eq!(hooks.environment.len(), 1);
        assert_eq!(hooks.channel, StatusChannel::None);
    }
}
