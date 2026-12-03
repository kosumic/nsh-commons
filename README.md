# nsh-about

Build an About screen for a Native Shell 0.8 Rust app. The crate provides the
scrolling panel, app identity, branded resource rows and optional copy-link
button. The host supplies its artwork, text, destinations and navigation.

To extract the crate later, copy this entire directory and point the consuming
app’s dependency at its new location. Both icons ship inside the crate.

For an app in a sibling checkout, add the local dependency to Cargo.toml:

```toml
[dependencies]
nsh-about = { path = "../tradingVibe/crates/nsh-about" }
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
