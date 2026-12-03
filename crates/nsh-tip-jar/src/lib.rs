#![doc = include_str!("../README.md")]

use nsh_base::{
    accordion, accordion_header, accordion_item, accordion_panel, accordion_trigger, theme,
};
use nsh_core::{element::ImageSrc, prelude::*};

mod store;
mod wallet;
pub use store::{PurchaseOutcome, StoreLabels, StoreProduct, store_tip_jar};
pub use wallet::{Destination, WalletLabels, wallet_tip_jar};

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
) -> View {
    let open = signal(Vec::<SharedString>::new());
    let trigger = accordion_trigger().accessibility_label(title).flex_row().items_center()
        .gap_3().p_4().min_h_16().rounded_lg()
        .hover(|s| s.bg(|| theme().muted)).active(|s| s.bg(|| theme().accent))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
        .child(view().min_w_0().flex_1().gap_1().child(heading(title)).child(caption(subtitle)))
        .child(svg(move || ImageSrc::svg_markup(if open.with(|v| v.is_empty()) {
            r#"<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m6 3 5 5-5 5"/></svg>"#
        } else {
            r#"<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m3 6 5 5 5-5"/></svg>"#
        })).w_4().h_4().text_color(|| theme().muted_foreground).accessibility_elements_hidden(true));
    view()
        .rounded_lg()
        .border_1()
        .border_color(|| theme().border)
        .bg(|| theme().card)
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
                            accordion_panel()
                                .reveal(true)
                                .child(body.px_4().pb_4().gap_3()),
                        ),
                ),
        )
}
