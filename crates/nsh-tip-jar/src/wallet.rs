use super::{button, caption, heading, section};
use nsh_base::{radio, radio_group, theme};
use nsh_core::{
    element::{ClipboardWrite, ImageSrc},
    prelude::*,
};
use qrcode::QrCode;

#[derive(Clone, Copy)]
pub struct Destination {
    pub token: &'static str,
    pub network: &'static str,
    pub address: &'static str,
    pub token_svg: Option<&'static str>,
    pub network_svg: Option<&'static str>,
}
impl Destination {
    pub const fn new(token: &'static str, network: &'static str, address: &'static str) -> Self {
        Self {
            token,
            network,
            address,
            token_svg: None,
            network_svg: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct WalletLabels {
    pub title: &'static str,
    pub description: &'static str,
    pub choose: &'static str,
    pub instructions: fn(Destination) -> String,
    pub copy: &'static str,
    pub copied: &'static str,
    pub requested: &'static str,
    pub failed: &'static str,
    pub qr_label: &'static str,
    pub unavailable: &'static str,
}
impl Default for WalletLabels {
    fn default() -> Self {
        Self {
            title: "Tip jar",
            description: "Support development",
            choose: "Token and network",
            instructions: |d| format!("Send {} on {} to this address.", d.token, d.network),
            copy: "Copy address",
            copied: "Address copied.",
            requested: "Copy requested.",
            failed: "Couldn’t copy the address.",
            qr_label: "Recipient address QR code",
            unavailable: "Wallet tips are unavailable.",
        }
    }
}

fn wallet_details(d: Destination, labels: WalletLabels) -> View {
    let result = signal(None::<ClipboardWrite>);
    let copying = signal(false);
    let qr = QrCode::new(d.address.as_bytes()).ok().map(|code| {
        let xml = code.render::<qrcode::render::svg::Color>().build();
        svg(ImageSrc::svg_markup(&xml))
            .size(px(208.0))
            .w_full()
            .max_w(px(208.0))
            .self_center()
            .label(labels.qr_label)
    });
    view()
        .gap_3()
        .child(caption((labels.instructions)(d)))
        .children(qr)
        .child(
            view()
                .flex_row()
                .items_center()
                .p_3()
                .gap_2()
                .rounded_lg()
                .border_1()
                .border_color(|| theme().border)
                .child(
                    text(d.address)
                        .font_family(super::SANS)
                        .min_w_0()
                        .flex_1()
                        .text_sm()
                        .selectable(true)
                        .text_color(|| theme().foreground),
                )
                .child(
                    button()
                        .w_12()
                        .flex_shrink_0()
                        .accessibility_label(Some(labels.copy.into()))
                        .child(
                            svg(ImageSrc::svg_markup(include_str!("../assets/copy.svg")))
                                .w_5()
                                .h_5()
                                .text_color(|| theme().foreground)
                                .accessibility_elements_hidden(true),
                        )
                        .disabled(move || copying.get())
                        .on_press(move || {
                            if copying.get_untracked() {
                                return;
                            }
                            copying.set(true);
                            let request = set_clipboard(d.address);
                            spawn(async move {
                                let r = request.await;
                                batch(|| {
                                    result.set(Some(r));
                                    copying.set(false);
                                });
                            });
                        }),
                ),
        )
        .child(when(
            move || result.get().is_some(),
            move || {
                caption(move || match result.get() {
                    Some(ClipboardWrite::Written) => labels.copied,
                    Some(ClipboardWrite::Requested) => labels.requested,
                    Some(ClipboardWrite::Failed) => labels.failed,
                    None => "",
                })
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
            },
        ))
}

/// A wallet Tip Jar. Configuration is supplied by the host. Empty destinations
/// are omitted. Switching destinations remounts the corresponding copy feedback.
pub fn wallet_tip_jar(destinations: Vec<Destination>, labels: WalletLabels) -> View {
    let selected = signal(0usize);
    let options: Vec<_> = destinations
        .into_iter()
        .filter(|d| {
            !d.address.trim().is_empty()
                && !d.token.trim().is_empty()
                && !d.network.trim().is_empty()
        })
        .collect();
    let mut body = view();
    if options.is_empty() {
        body = body.child(caption(labels.unavailable));
    } else {
        let choices = options.iter().copied().enumerate().map(|(index, d)| {
            radio()
                .checked(move || selected.get() == index)
                .on_change(move |_: &bool| selected.set(index))
                .accessibility_label(Some(format!("{} · {}", d.token, d.network).into()))
                .flex_1()
                .min_w_24()
                .min_h_16()
                .justify_center()
                .px_3()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(move || {
                    if selected.get() == index {
                        theme().primary
                    } else {
                        theme().border
                    }
                })
                .bg(move || {
                    if selected.get() == index {
                        theme().accent
                    } else {
                        theme().card
                    }
                })
                .hover(|s| s.bg(|| theme().muted))
                .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .children(d.token_svg.map(|s| {
                            svg(ImageSrc::svg_markup(s))
                                .w_6()
                                .h_6()
                                .accessibility_elements_hidden(true)
                        }))
                        .child(
                            view().min_w_0().gap_1().child(heading(d.token)).child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .children(d.network_svg.map(|s| {
                                        svg(ImageSrc::svg_markup(s))
                                            .w_4()
                                            .h_4()
                                            .accessibility_elements_hidden(true)
                                    }))
                                    .child(caption(d.network)),
                            ),
                        ),
                )
        });
        body = body
            .child(
                radio_group()
                    .flex_row()
                    .flex_wrap()
                    .accessibility_label(Some(labels.choose.into()))
                    .gap_2()
                    .children(choices),
            )
            .children(options.into_iter().enumerate().map(|(index, d)| {
                when(
                    move || selected.get() == index,
                    move || wallet_details(d, labels),
                )
            }));
    }
    section(labels.title, labels.description, || {}, body)
}
