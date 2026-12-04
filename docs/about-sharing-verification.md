# About sharing verification

Verified on 2026-12-04 with NSH 0.8.0 and Rust 1.99, using the Trading Vibe Nix
shell. Only the shared component changed; no consumer dependency was updated.

The sharing section contains an offline QR code, a clickable install URL and one
filled primary Share app button. It has no Copy app link button. The existing
optional copy action on unrelated resource rows remains a separate API.

## Automated checks

- Five sharing integration tests passed after removing the copy action.
- Both nsh-about documentation examples compiled and passed.
- `cargo clippy -p nsh-about --all-targets --locked -- -D warnings` passed.
- `cargo fmt --all --check` and `git diff --check` passed.
- The full workspace tests and all-target check passed during the initial feature
  implementation; the focused sharing and documentation tests were rerun for this change.

The headless tests activate the real install link and Share app control, check the
exact destination sent to the host adapter, verify the absence of the copy button,
and traverse from the link directly to Share app using Tab/Return. They cover
sharing success, cancellation, failure, unavailability and a delayed request. A
pending share is disabled until the host confirms completion. Locale labels change
while mounted. Both themes fit a 320pt Android phone at 150% text size, with 48pt
action targets and a square QR. Oversized QR payloads return an encoding error.

## Native visual review

A temporary Linux GTK preview ran in Xvfb at standard display scale, with a
360×640 window. The adapter returned `Unavailable`; no share sheet was simulated.
Updated [light](about-sharing-light.png) and [dark](about-sharing-dark.png)
previews show the complete sharing section without a copy button. ZBar decoded
both rendered screenshots to:

```text
https://example.org/install?platform=all&source=about
```

Clicking Share app displayed `Sharing is unavailable on this device`, matching
the adapter's result. Native hover, mouse-down and result frames were inspected
in both themes. Temporary state captures are excluded from Git.

| Finishing group | Result |
| --- | --- |
| Radius | Existing rounded panel and control; square QR artwork preserves its quiet zone. |
| Typography | Existing font family and text scales; action label and wrapped URL remain readable. |
| Spacing | Shared 4pt spacing scale; no overlapping controls or nested scrolling. |
| Alignment | Centered heading, QR and URL; full-width primary action aligns to the content edges. |
| Color | Both themes use semantic tokens. Share app uses primary/primary-foreground. The encoded QR stays black on white. |
| Hover | Native frames show the primary fill's subtle opacity change in both themes. |
| Pressed | Native mouse-down frames reviewed with the stronger primary fill opacity change. |
| Other states | Share result feedback inspected natively. Pending, cancellation and failure covered headlessly; pending exposes busy state and uses a dimmed disabled style. Native pending appearance was not captured. |
| Motion | Shared color transitions use duration-fast, zero with reduced motion. No entrance, continuous animation or sound. Feedback updates in place. |
| Keyboard/accessibility | Tab/Return activates the link and then Share app headlessly. Semantic roles, reactive names and polite feedback remain. The focus ring was inspected natively during initial implementation. |

The DESIGN.md motion inventory maps each change to the existing controls or inline
feedback. The component adds no overlay: native share-sheet animation,
capabilities and focus restoration belong to the host adapter and were not
verified. Real iOS/Android rendering and a screen reader were not available in
this review. Large Chinese text was checked by headless layout, not by a native
screenshot. Animation timing was not profiled.

Design review: one destination supplies the QR, install link and single primary
action. Artwork is generated offline, errors and cancellation reflect the actual
result, labels are localizable, and the host retains navigation and platform
ownership.
