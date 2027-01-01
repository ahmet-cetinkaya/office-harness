// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// Each name of an identity. The pattern names every field and has no `..`, so
/// a new field does not compile until it is compared here too.
fn names(identity: AppIdentity) -> [&'static str; 5] {
    let AppIdentity {
        application,
        bundle_identifier,
        login_item,
        keyring_service,
        attachment_copies_folder,
    } = identity;
    [
        application,
        bundle_identifier,
        login_item,
        keyring_service,
        attachment_copies_folder,
    ]
}

#[test]
fn a_development_build_shares_no_name_with_a_release_build() {
    let release = names(RELEASE_IDENTITY);

    for name in names(DEVELOPMENT_IDENTITY) {
        assert!(!release.contains(&name), "{name} is shared");
    }
}

#[test]
fn a_release_build_keeps_the_names_of_the_first_release() {
    assert_eq!(
        names(RELEASE_IDENTITY),
        [
            "office-harness",
            "me.ahmetcetinkaya.office-harness",
            "office-harnessd",
            "office-harness",
            "office-harness-attachment-copies",
        ]
    );
}

#[test]
fn the_bundle_identifier_ends_with_the_application() {
    for identity in [RELEASE_IDENTITY, DEVELOPMENT_IDENTITY] {
        assert_eq!(
            identity.bundle_identifier,
            [APP_QUALIFIER, APP_ORGANIZATION, identity.application].join(".")
        );
    }
}

#[test]
fn the_identity_follows_the_kind_of_build() {
    let expected = if cfg!(debug_assertions) {
        DEVELOPMENT_IDENTITY
    } else {
        RELEASE_IDENTITY
    };

    assert_eq!(APP_IDENTITY, expected);
}
