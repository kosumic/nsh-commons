# nsh-about

Build an About screen for a Native Shell 0.8 Rust app. The crate provides the
scrolling panel, app identity, branded resource rows and optional copy-link
button. The host supplies its artwork, text, destinations and navigation.

Add the crate to your app’s Cargo.toml.

```toml
[dependencies]
nsh-about = { git = "https://github.com/kosumic/nsh-commons", tag = "v0.3.0" }
```

```rust
use nsh_about::{Mark, content, identity, link, section};
use nsh_core::prelude::*;

fn about(app_icon: impl IntoElement) -> impl IntoElement {
    let mark = Mark::Icon(r#"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="6"/></svg>"#);
    let docs = link("https://example.org/docs", "Read documentation",
                    "Documentation", "example.org/docs", mark);
    content([
        identity(app_icon, "Field Notes", "A field journal", env!("CARGO_PKG_VERSION")),
        section("Resources").child(docs),
    ])
}
```

Embed the scroll view in the host’s page surface. Pass reactive closures for
localized labels. Use `ResourceLink::with_copy` to attach a copy button and
format feedback for the platform’s clipboard result.

Enable the host’s `openUrl` capability for external links and `clipboard` for the
copy button. Optional theme tokens `brand-ink`, `brand-on-ink` and `duration-fast`
customize the badges and transitions.

## Open-source licenses

Add `licenses_entry(title, on_open)` to About and have your navigation open
a page containing `licenses(notices, source_label)`. Each `LicenseNotice`
supplies the project, license name, attribution, source URL and bundled full
text. Project names must be unique within the list. The source label receives
the project name for localization. Disclosures work offline, and the source
links use the host’s `openUrl` capability.

Include `NSH_ABOUT_NOTICE` in the list to show this crate’s own notice.
nsh-about is distributed under the [MIT License](LICENSE).
