// SPDX-License-Identifier: AGPL-3.0-or-later

//! Setting rules: each carried key goes through the office's own parser with
//! its range. A key that this build does not know is refused too, because the
//! office fails to load an unknown stored key.

use agent_domain::value_objects::{SettingKey, Settings};
use backup_domain::{OfficeDocument, Refusal};

const RECORD: &str = "settings";

/// # Errors
/// The `Refusal` of the first setting that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut office = Settings::default();
    for (name, value) in document.settings.entries() {
        let Some(value) = value else { continue };
        let key = SettingKey::parse(name)
            .map_err(|_| Refusal::new(RECORD, name, "this build does not know the setting"))?;
        office.set_from_text(key, value).map_err(|_| {
            Refusal::new(
                RECORD,
                name,
                "the value is not in the form or range of this setting",
            )
        })?;
    }
    Ok(())
}
