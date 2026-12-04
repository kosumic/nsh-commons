//! Offline app discovery and host-provided sharing.
use super::{SANS, caption, link::duration};
use nsh_base::theme;
use nsh_core::{element::ImageSrc, prelude::*};
use qrcode::QrCode;
use std::future::Future;

/// QR encoding failures, including destinations too long for a QR code.
pub use qrcode::types::QrError;

/// The destination passed to the host's platform share adapter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShareRequest {
    /// The same URL encoded in the QR code and used by the install link.
    pub url: SharedString,
}

/// The actual result reported by the host's platform share adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShareOutcome {
    /// The platform confirmed sharing.
    Shared,
    /// The user dismissed the share sheet without sharing.
    Cancelled,
    /// Sharing is unsupported or its capability was refused.
    Unavailable,
    /// The platform failed to share the destination.
    Failed,
}

/// An offline QR code and external URL, with an opt-in share action.
/// Signals and pending tasks belong to the caller's mounted owner.
pub struct AppShare {
    url: SharedString,
    panel: View,
}

impl IntoElement for AppShare {
    fn into_element(self) -> AnyElement {
        self.panel.into_element()
    }
}

/// Build a sharing section for one destination. All labels accept reactive
/// translations. Encoding fails explicitly rather than displaying a broken QR.
/// The QR retains its white quiet zone in both themes and shrinks on narrow views.
pub fn share_app(
    url: impl Into<SharedString>,
    title: impl IntoReactive<SharedString>,
    qr_label: impl IntoReactive<SharedString>,
) -> Result<AppShare, QrError> {
    let url = url.into();
    let qr = QrCode::new(url.as_bytes())?
        .render::<qrcode::render::svg::Color>()
        .quiet_zone(true)
        .build();
    let qr_label = qr_label.into_reactive();
    let panel = view()
        .gap_3()
        .child(
            caption(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_center(),
        )
        .child(
            view()
                .w_full()
                .max_w(px(240.0))
                .self_center()
                .aspect_square()
                .child(
                    svg(ImageSrc::svg_markup(&qr))
                        .w_full()
                        .h_full()
                        .label(move || qr_label.get()),
                ),
        )
        .child(
            nsh_base::link()
                .href(Some(url.clone()))
                .min_h_12()
                .px_2()
                .py_2()
                .items_center()
                .justify_center()
                .rounded_lg()
                .hover(|s| s.bg(|| theme().muted))
                .active(|s| s.bg(|| theme().accent))
                .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
                .transition_colors()
                .duration(duration)
                .child(
                    text(url.clone())
                        .font_family(SANS)
                        .text_sm()
                        .text_center()
                        .underline()
                        .text_color(|| theme().primary),
                ),
        );
    Ok(AppShare { url, panel })
}

fn action(label: impl IntoReactive<SharedString>, icon: &'static str) -> nsh_base::ButtonElement {
    nsh_base::button()
        .min_h_12()
        .px_3()
        .py_2()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_lg()
        .border_1()
        .border_color(|| theme().primary)
        .bg(|| theme().primary)
        .hover(|s| s.bg(|| theme().primary.opacity(0.9)))
        .active(|s| s.bg(|| theme().primary.opacity(0.8)))
        .disabled_style(|s| s.opacity(0.5))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
        .transition_colors()
        .duration(duration)
        .child(
            svg(ImageSrc::svg_markup(icon))
                .w_4()
                .h_4()
                .flex_shrink_0()
                .text_color(|| theme().primary_foreground)
                .accessibility_elements_hidden(true),
        )
        .child(
            text(label)
                .font_family(SANS)
                .text_base()
                .text_center()
                .flex_shrink(1.0)
                .text_color(|| theme().primary_foreground),
        )
}

fn request_action<T, F>(
    label: impl IntoReactive<SharedString>,
    icon: &'static str,
    request: impl Fn() -> F + 'static,
    message: impl Fn(T) -> String + Copy + 'static,
) -> View
where
    T: Clone + PartialEq + 'static,
    F: Future<Output = T> + 'static,
{
    let result = signal(None::<T>);
    let pending = signal(false);
    let owner = nsh_core::element::Owner::current();
    view()
        .gap_2()
        .child(
            action(label, icon)
                .disabled(move || pending.get())
                .busy(move || pending.get())
                .on_press(move || {
                    if pending.get_untracked() {
                        return;
                    }
                    batch(|| {
                        pending.set(true);
                        result.set(None);
                    });
                    let answer = request();
                    owner.run(|| {
                        spawn(async move {
                            let outcome = answer.await;
                            batch(|| {
                                result.set(Some(outcome));
                                pending.set(false);
                            });
                        })
                    });
                }),
        )
        .child(when(
            move || result.get().is_some(),
            move || {
                caption(move || result.get().map(message).unwrap_or_default())
                    .text_center()
                    .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
            },
        ))
}

impl AppShare {
    /// Append a share button using the host's platform adapter. NSH 0.8 does not
    /// provide a native share-sheet API. The adapter is called synchronously on
    /// activation so web hosts can retain the user gesture, then its future is
    /// awaited with the button disabled. It receives this section's exact URL.
    /// The adapter owns native presentation, capability checks and focus return.
    /// Feedback must describe its actual result; return an empty string for a
    /// silent cancellation. Unsupported sharing never masquerades as success.
    pub fn with_share<F>(
        mut self,
        label: impl IntoReactive<SharedString>,
        share: impl Fn(ShareRequest) -> F + 'static,
        message: impl Fn(ShareOutcome) -> String + Copy + 'static,
    ) -> Self
    where
        F: Future<Output = ShareOutcome> + 'static,
    {
        let url = self.url.clone();
        self.panel = self.panel.child(request_action(
            label,
            include_str!("../assets/share.svg"),
            move || share(ShareRequest { url: url.clone() }),
            message,
        ));
        self
    }
}
