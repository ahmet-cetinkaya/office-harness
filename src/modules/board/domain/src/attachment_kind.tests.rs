// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const WEBP_START: &[u8] = b"RIFF\x24\x00\x00\x00WEBPVP8 ";

#[test]
fn the_allowed_extensions_give_their_kind_whatever_the_case() {
    let allowed = [
        ("png", AttachmentKind::Png),
        ("PNG", AttachmentKind::Png),
        ("jpg", AttachmentKind::Jpeg),
        ("jpeg", AttachmentKind::Jpeg),
        ("gif", AttachmentKind::Gif),
        ("webp", AttachmentKind::Webp),
        ("pdf", AttachmentKind::Pdf),
        ("zip", AttachmentKind::Zip),
        ("txt", AttachmentKind::Text),
        ("md", AttachmentKind::Text),
        ("log", AttachmentKind::Text),
        ("csv", AttachmentKind::Text),
        ("json", AttachmentKind::Text),
        ("yaml", AttachmentKind::Text),
        ("yml", AttachmentKind::Text),
        ("toml", AttachmentKind::Text),
        ("diff", AttachmentKind::Text),
        ("patch", AttachmentKind::Text),
    ];
    for (extension, kind) in allowed {
        assert_eq!(AttachmentKind::from_extension(extension), Some(kind));
    }
}

#[test]
fn a_script_an_svg_and_a_program_are_not_allowed() {
    for extension in ["sh", "svg", "html", "js", "exe", "bat", "ps1", "", "png "] {
        assert_eq!(
            AttachmentKind::from_extension(extension),
            None,
            "{extension:?}"
        );
    }
}

#[test]
fn an_image_and_a_pdf_must_start_with_their_signature() {
    let starts: [(AttachmentKind, &[u8]); 6] = [
        (AttachmentKind::Png, b"\x89PNG\r\n\x1a\nrest"),
        (AttachmentKind::Jpeg, b"\xff\xd8\xff\xe0rest"),
        (AttachmentKind::Gif, b"GIF89arest"),
        (AttachmentKind::Gif, b"GIF87arest"),
        (AttachmentKind::Webp, WEBP_START),
        (AttachmentKind::Pdf, b"%PDF-1.7\n"),
    ];
    for (kind, start) in starts {
        assert!(kind.content_matches(start), "{kind}");
    }
}

#[test]
fn script_text_is_not_an_image_or_a_pdf() {
    let script: &[u8] = b"<script>alert(1)</script>";
    for kind in [
        AttachmentKind::Png,
        AttachmentKind::Jpeg,
        AttachmentKind::Gif,
        AttachmentKind::Webp,
        AttachmentKind::Pdf,
    ] {
        assert!(!kind.content_matches(script), "{kind}");
        assert!(!kind.content_matches(b""), "{kind} with no bytes");
    }
}

#[test]
fn a_riff_file_that_is_not_webp_is_refused() {
    assert!(!AttachmentKind::Webp.content_matches(b"RIFF\x24\x00\x00\x00WAVEfmt "));
    assert!(!AttachmentKind::Webp.content_matches(b"RIFF"));
}

#[test]
fn text_and_zip_are_not_read() {
    for kind in [AttachmentKind::Text, AttachmentKind::Zip] {
        assert!(kind.content_matches(b"anything at all"));
        assert!(kind.content_matches(b""));
    }
}

#[test]
fn a_kind_reads_back_from_its_text() {
    for kind in AttachmentKind::ALL {
        assert_eq!(kind.as_text().parse(), Ok(kind));
    }
    assert!("svg".parse::<AttachmentKind>().is_err());
}
