// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use super::*;

/// The test vectors of the contract: the Linux and macOS rows were checked
/// with the real `codex`; the Windows rows are computed only.
const POSIX_VECTORS: [(&str, &str); 7] = [
    (
        "UserPromptSubmit",
        "sha256:db160546e58f6cc80d690e4be18f896d2216cc4375f9f5d715fb0b0f68f2ddfd",
    ),
    (
        "PermissionRequest",
        "sha256:f4977567ef49277935c18fdf32bd9214c230aaf7f3c8a1cc26765c56e59861b2",
    ),
    (
        "PostToolUse",
        "sha256:7050e16f5465c0fbe443b9923073b6d14cf61c63d161c5e4497536383307edba",
    ),
    (
        "PreCompact",
        "sha256:17dae1d27d97ea312cc2e91656a4ba788eaed488edc42094576792022420df35",
    ),
    (
        "PostCompact",
        "sha256:8c2135188b0374afd69f411822347646bee755918c21f695240d03eb5fd232d3",
    ),
    (
        "Stop",
        "sha256:e93e9675dd1793ba44382c3d543fa7f92f55813a08b14f27949938585ca15027",
    ),
    (
        "Interrupt",
        "sha256:f3c305c678c2e8816004dca0ca33af83cbf914abbef2b60958fdc92b07341e39",
    ),
];

const WINDOWS_VECTORS: [(&str, &str); 7] = [
    (
        "UserPromptSubmit",
        "sha256:6317f3578614bcc0a941fc17b586666f7dca193962444a5aa3d5ac8c195d8ac5",
    ),
    (
        "PermissionRequest",
        "sha256:4a82021d12891243680ed27ca4f8f1e40ca1d55e19dadeb30b8e86a68d0d847f",
    ),
    (
        "PostToolUse",
        "sha256:f188aa0dd4bbf01cfcb64a8f30450216d11dfdab356690dbdd5ab23690f1b06f",
    ),
    (
        "PreCompact",
        "sha256:fd4157eea269387846642697a102696a95f6931f85ab5b6629475fc9a453fd27",
    ),
    (
        "PostCompact",
        "sha256:f1706aa60d93eac9c2ac13b41b470a200ac6bb61fcc8aa6f4e41251ca08f17aa",
    ),
    (
        "Stop",
        "sha256:8b63d597c532443b5636f1515d62a2f05f8b68fa93416a9cecea222b7bd56418",
    ),
    (
        "Interrupt",
        "sha256:f425472c94c161e337d372342cae084bde396a5eb31cbaea10881325e0b5c01b",
    ),
];

/// The value that the real `codex` accepts on Linux and macOS.
const POSIX_GOLDEN: &str = concat!(
    "hooks={UserPromptSubmit=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report UserPromptSubmit >/dev/null 2>&1 || :\",timeout=3}]}],",
    "PermissionRequest=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report PermissionRequest >/dev/null 2>&1 || :\",timeout=3}]}],",
    "PostToolUse=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report PostToolUse >/dev/null 2>&1 || :\",timeout=3}]}],",
    "PreCompact=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report PreCompact >/dev/null 2>&1 || :\",timeout=3}]}],",
    "PostCompact=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report PostCompact >/dev/null 2>&1 || :\",timeout=3}]}],",
    "Stop=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report Stop >/dev/null 2>&1 || :\",timeout=3}]}],",
    "Interrupt=[{hooks=[{type=\"command\",command=\"\\\"$OFFICE_HARNESS_CLI\\\" hook-report Interrupt >/dev/null 2>&1 || :\",timeout=3}]}],",
    "state={\"/<session-flags>/config.toml:user_prompt_submit:0:0\"={trusted_hash=\"sha256:db160546e58f6cc80d690e4be18f896d2216cc4375f9f5d715fb0b0f68f2ddfd\"},",
    "\"/<session-flags>/config.toml:permission_request:0:0\"={trusted_hash=\"sha256:f4977567ef49277935c18fdf32bd9214c230aaf7f3c8a1cc26765c56e59861b2\"},",
    "\"/<session-flags>/config.toml:post_tool_use:0:0\"={trusted_hash=\"sha256:7050e16f5465c0fbe443b9923073b6d14cf61c63d161c5e4497536383307edba\"},",
    "\"/<session-flags>/config.toml:pre_compact:0:0\"={trusted_hash=\"sha256:17dae1d27d97ea312cc2e91656a4ba788eaed488edc42094576792022420df35\"},",
    "\"/<session-flags>/config.toml:post_compact:0:0\"={trusted_hash=\"sha256:8c2135188b0374afd69f411822347646bee755918c21f695240d03eb5fd232d3\"},",
    "\"/<session-flags>/config.toml:stop:0:0\"={trusted_hash=\"sha256:e93e9675dd1793ba44382c3d543fa7f92f55813a08b14f27949938585ca15027\"},",
    "\"/<session-flags>/config.toml:interrupt:0:0\"={trusted_hash=\"sha256:f3c305c678c2e8816004dca0ca33af83cbf914abbef2b60958fdc92b07341e39\"}}}",
);

/// The value for Windows, which stays off until a real Windows check passes.
const WINDOWS_GOLDEN: &str = concat!(
    "hooks={UserPromptSubmit=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report UserPromptSubmit | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "PermissionRequest=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report PermissionRequest | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "PostToolUse=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report PostToolUse | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "PreCompact=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report PreCompact | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "PostCompact=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report PostCompact | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "Stop=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report Stop | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "Interrupt=[{hooks=[{type=\"command\",command=\"try { & $env:OFFICE_HARNESS_CLI hook-report Interrupt | Out-Null } catch { }; exit 0\",timeout=3}]}],",
    "state={\"/<session-flags>/config.toml:user_prompt_submit:0:0\"={trusted_hash=\"sha256:6317f3578614bcc0a941fc17b586666f7dca193962444a5aa3d5ac8c195d8ac5\"},",
    "\"/<session-flags>/config.toml:permission_request:0:0\"={trusted_hash=\"sha256:4a82021d12891243680ed27ca4f8f1e40ca1d55e19dadeb30b8e86a68d0d847f\"},",
    "\"/<session-flags>/config.toml:post_tool_use:0:0\"={trusted_hash=\"sha256:f188aa0dd4bbf01cfcb64a8f30450216d11dfdab356690dbdd5ab23690f1b06f\"},",
    "\"/<session-flags>/config.toml:pre_compact:0:0\"={trusted_hash=\"sha256:fd4157eea269387846642697a102696a95f6931f85ab5b6629475fc9a453fd27\"},",
    "\"/<session-flags>/config.toml:post_compact:0:0\"={trusted_hash=\"sha256:f1706aa60d93eac9c2ac13b41b470a200ac6bb61fcc8aa6f4e41251ca08f17aa\"},",
    "\"/<session-flags>/config.toml:stop:0:0\"={trusted_hash=\"sha256:8b63d597c532443b5636f1515d62a2f05f8b68fa93416a9cecea222b7bd56418\"},",
    "\"/<session-flags>/config.toml:interrupt:0:0\"={trusted_hash=\"sha256:f425472c94c161e337d372342cae084bde396a5eb31cbaea10881325e0b5c01b\"}}}",
);

#[test]
fn the_posix_value_is_the_golden_text() {
    assert_eq!(status_option_value(HookShellSystem::Posix), POSIX_GOLDEN);
}

#[test]
fn the_windows_value_is_the_golden_text() {
    assert_eq!(
        status_option_value(HookShellSystem::Windows),
        WINDOWS_GOLDEN
    );
}

#[test]
fn every_hash_is_the_vector_of_its_event_and_system() {
    for (system, vectors) in [
        (HookShellSystem::Posix, POSIX_VECTORS),
        (HookShellSystem::Windows, WINDOWS_VECTORS),
    ] {
        let value = status_option_value(system);
        for ((name, hash), event) in vectors.iter().zip(&HOOKED_EVENTS) {
            assert_eq!(*name, event.name);
            assert_eq!(trust_hash(event, system), *hash, "{system:?} {name}");
            assert!(
                value.contains(&format!("trusted_hash=\"{hash}\"")),
                "{system:?} {name}"
            );
        }
    }
}

#[test]
fn the_value_holds_no_session_data() {
    for system in [HookShellSystem::Posix, HookShellSystem::Windows] {
        let value = status_option_value(system);
        for forbidden in [
            "OFFICE_HARNESS_HOOK_SECRET",
            "OFFICE_HARNESS_HOOK_URL",
            "127.0.0.1",
            "http",
            "Bearer",
        ] {
            assert!(!value.contains(forbidden), "{forbidden}");
        }
        assert_eq!(
            value.matches("$OFFICE_HARNESS_CLI").count()
                + value.matches("$env:OFFICE_HARNESS_CLI").count(),
            7
        );
        assert!(!value.contains('\n'));
    }
}

#[test]
fn the_value_does_not_change_between_calls() {
    assert_eq!(
        status_option_value(HookShellSystem::Posix),
        status_option_value(HookShellSystem::Posix)
    );
}

fn reason_of(offer: StatusOptionsOffer) -> Option<String> {
    match offer {
        StatusOptionsOffer::Unavailable(reason) => Some(reason),
        StatusOptionsOffer::Value(_) => None,
    }
}

#[test]
fn windows_gets_no_option_until_its_check_passed() {
    assert_eq!(
        reason_of(offer_for(HookShellSystem::Windows, None, false)).as_deref(),
        Some("codex status hooks are not checked on Windows yet, so it runs without status hooks")
    );
    assert_eq!(
        offer_for(HookShellSystem::Windows, None, true),
        StatusOptionsOffer::Value(status_option_value(HookShellSystem::Windows))
    );
}

#[test]
fn a_powershell_login_shell_gives_the_shell_reason_and_other_shells_none() {
    for shell in [
        "/usr/bin/pwsh",
        "/opt/microsoft/powershell/7/pwsh",
        "/usr/bin/powershell",
    ] {
        assert_eq!(
            reason_of(offer_for(
                HookShellSystem::Posix,
                Some(Path::new(shell)),
                false
            ))
            .as_deref(),
            Some("the hook shell of codex is PowerShell on this system"),
            "{shell}"
        );
    }
    for shell in ["/usr/bin/fish", "/bin/bash", "/usr/bin/zsh", "/bin/sh"] {
        assert_eq!(
            offer_for(HookShellSystem::Posix, Some(Path::new(shell)), false),
            StatusOptionsOffer::Value(status_option_value(HookShellSystem::Posix)),
            "{shell}"
        );
    }
    assert_eq!(
        offer_for(HookShellSystem::Posix, None, false),
        StatusOptionsOffer::Value(status_option_value(HookShellSystem::Posix))
    );
}
