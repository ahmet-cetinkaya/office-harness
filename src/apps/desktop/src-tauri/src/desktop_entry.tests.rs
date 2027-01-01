// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

use wire::RELEASE_IDENTITY;

const TEMPLATE_KEY: &str = "/bundle/linux/deb/desktopTemplate";
const TEMPLATE: &str = include_str!("../packaging/office-harness.desktop.hbs");

fn config() -> Value {
    serde_json::from_str(include_str!("../tauri.conf.json")).expect("the config is JSON")
}

#[test]
fn the_name_is_that_of_the_packaged_file() {
    // The bundler names the file `{productName}.desktop` in the .deb and in the
    // AppImage.
    assert_eq!(config()["productName"], RELEASE_IDENTITY.application);
}

#[test]
fn the_packaged_file_names_the_window_class_as_the_app_does() {
    // The AppImage takes the template of the .deb too.
    assert_eq!(
        config().pointer(TEMPLATE_KEY).and_then(Value::as_str),
        Some("packaging/office-harness.desktop.hbs")
    );
    // `name` is `productName`; `exec`, the default, is the program file.
    assert!(TEMPLATE.contains("\nStartupWMClass={{name}}\n"));
}
