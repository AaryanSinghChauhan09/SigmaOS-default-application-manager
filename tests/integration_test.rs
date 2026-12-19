// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use default_application_manager::{desktop_mimetypes, parse_mimeapps, resolve};

#[test]
fn mimeapps_parse_and_resolve_default_handler() {
    // Arrange
    let text = "[Default Applications]\ntext/plain=sigma-editor.desktop;\n";
    let desktop = "[Desktop Entry]\nMimeType=text/plain;text/markdown;\n";

    // Act
    let apps = parse_mimeapps(text);
    let mimes = desktop_mimetypes(desktop);

    // Assert
    assert_eq!(
        resolve(&apps, "text/plain").as_deref(),
        Some("sigma-editor.desktop")
    );
    assert_eq!(mimes, vec!["text/plain", "text/markdown"]);
}
