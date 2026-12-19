// SPDX-License-Identifier: AGPL-3.0-or-later

//! The running icons of the app in the palette that the person picked
//! (0071/FR-002). The webview draws the icon; the core only checks and shows
//! it, so the palette table stays in one place.

use tauri::image::Image;

/// The width and height of the icon that the webview draws, in pixels. The
/// installed macOS icon is full-bleed, so one drawing serves the window icon
/// and the Dock icon.
pub const ICON_SIDE: u32 = 512;

/// A 512 px icon of four flat colors is near 20 KiB; anything far larger is
/// not one of them.
pub const MAX_ICON_BYTES: usize = 256 * 1024;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// PNG puts its header chunk first: the chunk type at bytes 12 to 16, then
/// the width and the height as two big-endian 4-byte numbers.
const HEADER_TYPE: std::ops::Range<usize> = 12..16;
const HEADER_WIDTH: std::ops::Range<usize> = 16..20;
const HEADER_HEIGHT: std::ops::Range<usize> = 20..24;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum IconError {
    #[error("the icon is larger than {MAX_ICON_BYTES} bytes")]
    TooLarge,
    #[error("the icon is not a PNG image")]
    NotPng,
    #[error("the icon is not {ICON_SIDE} by {ICON_SIDE} pixels")]
    WrongSize,
}

/// The icon in `png`, after the checks that keep the decoder to small,
/// square PNG images of the one size that the webview draws.
pub fn decode_icon(png: &[u8]) -> Result<Image<'static>, IconError> {
    if png.len() > MAX_ICON_BYTES {
        return Err(IconError::TooLarge);
    }
    if !png.starts_with(PNG_SIGNATURE) || png.get(HEADER_TYPE) != Some(&b"IHDR"[..]) {
        return Err(IconError::NotPng);
    }
    // Checked before the decode, so a small file cannot claim a huge image.
    let side = ICON_SIDE.to_be_bytes();
    if png.get(HEADER_WIDTH) != Some(&side[..]) || png.get(HEADER_HEIGHT) != Some(&side[..]) {
        return Err(IconError::WrongSize);
    }
    Image::from_bytes(png).map_err(|_| IconError::NotPng)
}

/// Shows the icon in the Dock and the Cmd+Tab switcher while the app runs,
/// as Tauri does for a development build. AppKit takes it on the main thread
/// only; anywhere else the Dock keeps its icon (0071/FR-009).
#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "AppKit offers no safe call to set the icon")]
pub fn show_dock_icon(png: &[u8]) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(png);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };
    let app = NSApplication::sharedApplication(main_thread);
    // SAFETY: the image is a valid NSImage and this runs on the main thread.
    unsafe { app.setApplicationIconImage(Some(&image)) };
}

#[cfg(test)]
#[path = "app_icon.tests.rs"]
mod tests;
