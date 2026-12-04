# nsh-about

Build an About screen for a Native Shell 0.8 Rust app. The crate provides the
scrolling panel, app identity, branded resource rows, app-sharing section and optional copy-link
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

## App sharing (unreleased)

`share_app` creates a centered, offline QR code and clickable install URL.
Append `.with_share` for a filled primary Share app button. The QR, link and
share adapter all receive the same destination. The QR keeps its white quiet zone in light and dark themes and fits narrow panels. Every
label accepts reactive translations, as the other About components do.

This API is available in the current checkout; it is not in the `v0.3.0` tag
shown above. Use a path dependency while developing against this checkout.

```rust
use nsh_about::{AppShare, QrError, ShareOutcome, ShareRequest, share_app};
use std::future::Future;

fn app_sharing<F>(
    share: impl Fn(ShareRequest) -> F + 'static,
) -> Result<AppShare, QrError>
where
    F: Future<Output = ShareOutcome> + 'static,
{
    Ok(share_app(
        "https://example.org/install",
        "Share app",
        "Scan to install the app",
    )?
    .with_share("Share app", share, |outcome| match outcome {
        ShareOutcome::Shared => "App shared.".into(),
        ShareOutcome::Cancelled => String::new(),
        ShareOutcome::Unavailable => "Sharing is unavailable on this device.".into(),
        _ => "Could not share the app. Try again.".into(),
    }))
}
```

Append the result directly to `content` or another host-owned surface. QR
encoding errors are returned as `QrError`, so the host can handle an oversized
destination explicitly. The URL is fixed for the lifetime of the section;
rebuild it if the destination changes. Titles, action labels and the QR's
accessible label may change reactively without rebuilding it.

NSH 0.8 has no native share-sheet API. The host supplies a platform adapter
receiving `ShareRequest { url, .. }`, and returns `Shared`, `Cancelled`,
`Unavailable` or `Failed`. It owns capability checks, native presentation and
focus restoration. Call the platform sharing API when the callback runs; it is
invoked synchronously on activation, preserving the user gesture for web hosts.
A future completes when the platform reports the result. Only return `Shared`
for confirmed sharing. If sharing is unsupported, omit `.with_share` or return
`Unavailable` with localized feedback.

The Share app button disables during a pending request, guards repeated activation, and announces the host’s actual result in a polite live
region. Cancelled sharing need not display feedback. Pending tasks are scoped to
the caller's mounted owner. The section adds no overlay or nested scrolling.
Enable `openUrl` for the URL; the QR needs no network capability.
The host adapter declares any additional capabilities it needs.

See the native [light](../../docs/about-sharing-light.png) and
[dark](../../docs/about-sharing-dark.png) previews and the
[verification record](../../docs/about-sharing-verification.md).
