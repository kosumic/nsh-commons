use super::{Palette, caption, heading, section, whip_palette};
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

/// Whip's published recipients, in selector order. QR and clipboard use the same address.
pub const WHIP_DESTINATIONS: [Destination; 2] = [
    Destination {
        token: "USDC",
        network: "Base",
        address: "0x5424bcf743D265BA8Ac4ACdE0d0A5DfC187eeB05",
        token_svg: Some(include_str!("../assets/brand/usdc.svg")),
        network_svg: Some(include_str!("../assets/brand/base.svg")),
    },
    Destination {
        token: "USDT",
        network: "Solana",
        address: "59Nqb3jEvexJV7HAwHJDMrqnipaxhN7VJbJe7C7pz7uV",
        token_svg: Some(include_str!("../assets/brand/usdt.svg")),
        network_svg: Some(include_str!("../assets/brand/solana.svg")),
    },
];

/// Whip's wallet Tip Jar with its two recipients, original palette and English copy.
pub fn tip_jar() -> View {
    let labels = WalletLabels {
        description: "Support Whip’s development.",
        choose: "Choose a tip currency and network",
        instructions: |d| {
            format!(
                "Send any amount of {0} on the {1} network to this address. Select {0} and {1} in your wallet before sending.",
                d.token, d.network
            )
        },
        copy: "Copy wallet address",
        copied: "Wallet address copied.",
        failed: "Could not copy the address. You can select and copy it above.",
        qr_label: "Tip wallet address QR code",
        ..WalletLabels::default()
    };
    wallet(WHIP_DESTINATIONS.to_vec(), labels, whip_palette)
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

fn wallet_details(d: Destination, labels: WalletLabels, colors: Palette) -> View {
    let result = signal(None::<ClipboardWrite>);
    let copying = signal(false);
    let qr = QrCode::new(d.address.as_bytes()).ok().map(|code| {
        let xml = code.render::<qrcode::render::svg::Color>().build();
        view().w_full().max_w(px(240.0)).self_center().my_2().child(
            view()
                .w_full()
                .aspect_square()
                .rounded_xl()
                .overflow_hidden()
                .child(
                    svg(ImageSrc::svg_markup(&xml))
                        .w_full()
                        .h_full()
                        .label(labels.qr_label),
                ),
        )
    });
    view()
        .gap_2()
        .child(
            heading(format!("{} on {}", d.token, d.network))
                .text_color(move || colors().foreground),
        )
        .child(
            caption((labels.instructions)(d))
                .line_height(px(20.0))
                .text_color(move || colors().muted_foreground),
        )
        .children(qr)
        .child(
            view()
                .flex_row()
                .items_center()
                .p_3()
                .gap_2()
                .rounded_2xl()
                .border_1()
                .border_color(move || colors().border)
                .child(
                    text(d.address)
                        .font_family(super::SANS)
                        .min_w_0()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(24.0))
                        .selectable(true)
                        .text_color(move || colors().foreground),
                )
                .child(
                    nsh_base::button()
                        .w_12()
                        .h_12()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .hover(move |s| s.bg(move || colors().accent))
                        .active(|s| s.opacity(0.7))
                        .focus_visible(move |s| {
                            s.outline(px(2.0)).outline_color(move || colors().ring)
                        })
                        .flex_shrink_0()
                        .accessibility_label(Some(labels.copy.into()))
                        .child(
                            svg(ImageSrc::svg_markup(include_str!("../assets/copy.svg")))
                                .w_5()
                                .h_5()
                                .text_color(move || colors().muted_foreground)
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
                .text_color(move || colors().muted_foreground)
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
            },
        ))
}

/// A wallet Tip Jar. Configuration is supplied by the host. Empty destinations
/// are omitted. Switching destinations remounts the corresponding copy feedback.
pub fn wallet_tip_jar(destinations: Vec<Destination>, labels: WalletLabels) -> View {
    wallet(destinations, labels, theme)
}

fn wallet(destinations: Vec<Destination>, labels: WalletLabels, colors: Palette) -> View {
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
                .px_2()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(move || {
                    if selected.get() == index {
                        colors().primary
                    } else {
                        colors().border
                    }
                })
                .bg(move || {
                    if selected.get() == index {
                        colors().primary
                    } else {
                        colors().background
                    }
                })
                .hover(|s| s.opacity(0.9))
                .active(|s| s.opacity(0.7))
                .focus_visible(move |s| s.outline(px(2.0)).outline_color(move || colors().ring))
                .child(
                    view()
                        .flex_row()
                        .justify_center()
                        .items_center()
                        .gap_2()
                        .children(d.token_svg.map(|s| {
                            svg(ImageSrc::svg_markup(s))
                                .w_8()
                                .h_8()
                                .flex_shrink_0()
                                .accessibility_elements_hidden(true)
                        }))
                        .child(
                            view()
                                .min_w_0()
                                .items_center()
                                .child(heading(d.token).text_sm().text_color(move || {
                                    if selected.get() == index {
                                        colors().primary_foreground
                                    } else {
                                        colors().foreground
                                    }
                                }))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .children(d.network_svg.map(|s| {
                                            svg(ImageSrc::svg_markup(s))
                                                .size(px(14.0))
                                                .accessibility_elements_hidden(true)
                                        }))
                                        .child(caption(d.network).text_xs().text_color(
                                            move || {
                                                if selected.get() == index {
                                                    colors().primary_foreground
                                                } else {
                                                    colors().muted_foreground
                                                }
                                            },
                                        )),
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
                    move || wallet_details(d, labels, colors),
                )
            }));
    }
    section(labels.title, labels.description, || {}, body, colors)
}
