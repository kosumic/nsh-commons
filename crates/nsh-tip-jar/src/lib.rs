#![doc = include_str!("../README.md")]

use nsh_base::{
    accordion, accordion_header, accordion_item, accordion_panel, accordion_trigger, theme,
};
use nsh_core::{element::ImageSrc, prelude::*};

mod store;
mod wallet;
pub use store::{PurchaseOutcome, StoreLabels, StoreProduct, store_tip_jar};
pub use wallet::{Destination, WHIP_DESTINATIONS, WalletLabels, tip_jar, wallet_tip_jar};

use std::sync::{Arc, LazyLock};
type Palette = fn() -> Arc<nsh_base::Theme>;

fn whip_palette() -> Arc<nsh_base::Theme> {
    static PALETTE: LazyLock<Arc<nsh_base::Theme>> = LazyLock::new(|| {
        Arc::new(
            nsh_base::Theme::from_json(include_str!("../assets/whip-theme.json"))
                .expect("bundled Whip palette"),
        )
    });
    PALETTE.clone()
}

const SANS: &str = "Inter, Roboto, Helvetica Neue, Segoe UI, DejaVu Sans, sans-serif";

fn heading(value: impl IntoReactive<SharedString>) -> Text {
    text(value)
        .font_family(SANS)
        .text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(|| theme().foreground)
}

fn caption(value: impl IntoReactive<SharedString>) -> Text {
    text(value)
        .font_family(SANS)
        .text_sm()
        .text_color(|| theme().muted_foreground)
}

fn action(label: impl IntoReactive<SharedString>) -> nsh_base::ButtonElement {
    button().child(heading(label))
}

fn button() -> nsh_base::ButtonElement {
    nsh_base::button()
        .min_h_12()
        .px_3()
        .py_2()
        .justify_center()
        .items_center()
        .rounded_lg()
        .border_1()
        .border_color(|| theme().border)
        .bg(|| theme().card)
        .hover(|s| s.bg(|| theme().muted))
        .active(|s| s.bg(|| theme().accent))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
}

fn section(
    title: &'static str,
    subtitle: &'static str,
    on_open: impl Fn() + 'static,
    body: View,
    colors: Palette,
) -> View {
    let open = signal(Vec::<SharedString>::new());
    let badge = view()
        .w_10()
        .h_10()
        .rounded_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .bg(move || colors().accent)
        .accessibility_elements_hidden(true)
        .child(
            svg(ImageSrc::svg_markup(include_str!("../assets/heart.svg")))
                .w_5()
                .h_5()
                .text_color(move || colors().foreground),
        );
    let chevron = svg(move || ImageSrc::svg_markup(if open.with(|v| v.is_empty()) {
        r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m6 9 6 6 6-6"/></svg>"#
    } else {
        r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m6 15 6-6 6 6"/></svg>"#
    })).size(px(21.0)).flex_shrink_0().text_color(move || colors().muted_foreground)
        .accessibility_elements_hidden(true);
    let trigger = accordion_trigger()
        .accessibility_label(title)
        .flex_row()
        .items_center()
        .gap_2()
        .px_4()
        .py_3()
        .min_h(px(72.0))
        .hover(|s| s.opacity(0.9))
        .active(|s| s.opacity(0.7))
        .focus_visible(move |s| s.outline(px(2.0)).outline_color(move || colors().ring))
        .child(badge)
        .child(
            view()
                .min_w_0()
                .flex_1()
                .gap(px(2.0))
                .child(
                    heading(title)
                        .text_size(px(17.0))
                        .text_color(move || colors().foreground),
                )
                .child(
                    caption(subtitle)
                        .text_xs()
                        .text_color(move || colors().muted_foreground),
                ),
        )
        .child(chevron);
    view()
        .rounded_lg()
        .border_1()
        .border_color(move || colors().border)
        .bg(move || colors().card)
        .child(
            accordion()
                .value(open)
                .on_change(move |next: &Vec<SharedString>| {
                    open.set(next.clone());
                    if !next.is_empty() {
                        on_open();
                    }
                })
                .child(
                    accordion_item()
                        .value("tip-jar")
                        .child(accordion_header().level(2).child(trigger))
                        .child(
                            accordion_panel().reveal(true).child(
                                body.p_4()
                                    .gap_4()
                                    .border_t_1()
                                    .border_color(move || colors().border),
                            ),
                        ),
                ),
        )
}
