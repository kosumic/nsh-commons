//! Resource rows and their optional copy action.
use super::{SANS, caption};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use nsh_base::theme;
use nsh_core::{
    element::{ClipboardWrite, ImageSrc},
    prelude::*,
};

/// Decorative artwork supplied by the host. SVGs use `currentColor` for tint.
pub enum Mark {
    /// A monochrome logo on a contrasting badge.
    Brand(&'static str),
    /// A semantic icon on a muted badge.
    Icon(&'static str),
    /// A bundled full-color project mark.
    Png(&'static [u8]),
}

fn artwork(mark: Mark) -> AnyElement {
    let (svg_source, brand) = match mark {
        Mark::Png(bytes) => {
            return image(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
                .bg(|| theme().color("brand-on-ink").unwrap_or(theme().card))
                .w_10()
                .h_10()
                .rounded_lg()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .into_element();
        }
        Mark::Brand(source) => (source, true),
        Mark::Icon(source) => (source, false),
    };
    let glyph = svg(ImageSrc::svg_markup(svg_source))
        .w_5()
        .h_5()
        .text_color(move || {
            if brand {
                theme().color("brand-on-ink").unwrap_or(theme().background)
            } else {
                theme().primary
            }
        });
    view()
        .w_10()
        .h_10()
        .flex_shrink_0()
        .rounded_lg()
        .overflow_hidden()
        .items_center()
        .justify_center()
        .bg(move || {
            if brand {
                theme().color("brand-ink").unwrap_or(theme().foreground)
            } else {
                theme().muted
            }
        })
        .accessibility_elements_hidden(true)
        .child(glyph)
        .into_element()
}

pub(super) fn duration() -> f32 {
    if reduce_motion() {
        0.0
    } else {
        theme().number("duration-fast").unwrap_or(100.0)
    }
}

/// A native external link. Append it directly to a section or call [Self::with_copy].
pub struct ResourceLink {
    url: SharedString,
    row: nsh_base::LinkElement,
}

impl IntoElement for ResourceLink {
    fn into_element(self) -> AnyElement {
        self.row.into_element()
    }
}

/// Make a two-line resource row with a decorative mark and an accessible name.
pub fn link(
    url: impl Into<SharedString>,
    name: impl IntoReactive<SharedString>,
    title: impl IntoReactive<SharedString>,
    detail: impl IntoReactive<SharedString>,
    mark: Mark,
) -> ResourceLink {
    let url = url.into();
    let name = name.into_reactive();
    let row = nsh_base::link()
        .href(Some(url.clone()))
        .accessibility_label(move || Some(name.get()))
        .flex_row()
        .items_center()
        .min_h_16()
        .min_w_0()
        .px_3()
        .py_2()
        .gap_3()
        .rounded_lg()
        .border_1()
        .border_color(|| theme().border)
        .bg(|| theme().card)
        .hover(|s| s.bg(|| theme().muted))
        .active(|s| s.bg(|| theme().accent))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
        .transition_colors()
        .duration(duration)
        .child(artwork(mark))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    text(title)
                        .font_family(SANS)
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(|| theme().foreground),
                )
                .child(caption(detail)),
        )
        .child(
            svg(ImageSrc::svg_markup(include_str!(
                "../assets/arrow-up-right.svg"
            )))
            .w_4()
            .h_4()
            .flex_shrink_0()
            .text_color(|| theme().muted_foreground)
            .accessibility_elements_hidden(true),
        );
    ResourceLink { url, row }
}

impl ResourceLink {
    /// Add a keyboard-accessible button that copies this row's URL and announces
    /// the host's localized feedback for the platform's actual clipboard result.
    pub fn with_copy(
        self,
        button_name: impl IntoReactive<SharedString>,
        feedback: impl Fn(ClipboardWrite) -> String + Copy + 'static,
    ) -> View {
        let result = signal(None::<ClipboardWrite>);
        let copying = signal(false);
        let name = button_name.into_reactive();
        let copy = nsh_base::button()
            .w_12()
            .min_h_16()
            .flex_shrink_0()
            .rounded_lg()
            .border_1()
            .border_color(|| theme().border)
            .bg(|| theme().background)
            .items_center()
            .justify_center()
            .hover(|s| s.bg(|| theme().muted))
            .active(|s| s.bg(|| theme().accent))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
            .transition_colors()
            .duration(duration)
            .accessibility_label(move || Some(name.get()))
            .disabled(move || copying.get())
            .on_press(move || {
                copying.set(true);
                let answer = set_clipboard(self.url.to_string());
                spawn(async move {
                    let outcome = answer.await;
                    batch(|| {
                        result.set(Some(outcome));
                        copying.set(false);
                    });
                });
            })
            .child(
                svg(ImageSrc::svg_markup(include_str!("../assets/copy.svg")))
                    .w_4()
                    .h_4()
                    .text_color(|| theme().foreground)
                    .accessibility_elements_hidden(true),
            );
        view()
            .gap_2()
            .child(
                view()
                    .flex_row()
                    .items_stretch()
                    .gap_2()
                    .child(self.row.flex_1())
                    .child(copy),
            )
            .child(when(
                move || result.get().is_some(),
                move || {
                    caption(move || result.get().map(feedback).unwrap_or_default())
                        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                },
            ))
    }
}
