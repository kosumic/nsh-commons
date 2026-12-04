#![doc = include_str!("../README.md")]

use nsh_base::theme;
use nsh_core::prelude::*;

mod link;
pub use link::{Mark, ResourceLink, link};

const SANS: &str = "Inter, Roboto, Helvetica Neue, Segoe UI, DejaVu Sans, sans-serif";

fn caption(value: impl IntoReactive<SharedString>) -> Text {
    text(value)
        .font_family(SANS)
        .text_sm()
        .text_color(|| theme().muted_foreground)
}

/// A vertically scrolling, outlined panel. Supply its sections in reading order.
pub fn content(sections: impl IntoIterator<Item = impl IntoElement>) -> nsh_core::element::Scroll {
    let panel = view()
        .p_4()
        .gap_6()
        .rounded_xl()
        .border_1()
        .border_color(|| theme().border)
        .bg(|| theme().background)
        .children(sections);
    scroll().flex_1().child(
        view()
            .font_family(SANS)
            .p_4()
            .pb(|| px(16.0 + safe_area().bottom.0))
            .child(panel),
    )
}

/// A labeled group. Append resource rows with `.child()`.
pub fn section(title: impl IntoReactive<SharedString>) -> View {
    view()
        .gap_2()
        .child(caption(title).font_weight(FontWeight::SEMIBOLD))
}

/// Centered app identity. The caller supplies the formatted version and build.
pub fn identity(
    icon: impl IntoElement,
    name: impl IntoReactive<SharedString>,
    tagline: impl IntoReactive<SharedString>,
    version: impl IntoReactive<SharedString>,
) -> View {
    view()
        .items_center()
        .gap_2()
        .py_4()
        .child(
            view()
                .w_20()
                .h_20()
                .items_stretch()
                .justify_center()
                .accessibility_elements_hidden(true)
                .child(icon),
        )
        .child(
            text(name)
                .font_family(SANS)
                .text_3xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| theme().foreground)
                .text_center(),
        )
        .child(caption(tagline).text_center())
        .child(caption(version).text_center())
}

mod licenses;
pub use licenses::{LicenseNotice, NSH_ABOUT_NOTICE, licenses, licenses_entry};

mod share;
pub use share::{AppShare, QrError, ShareOutcome, ShareRequest, share_app};
