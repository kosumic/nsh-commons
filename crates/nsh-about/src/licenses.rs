//! Host-supplied open-source notices, rendered locally.
use super::{SANS, caption, content};
use nsh_base::{
    accordion, accordion_header, accordion_item, accordion_panel, accordion_trigger, theme,
};
use nsh_core::{element::ImageSrc, prelude::*};

/// The original legal text and attribution supplied by a shipped project.
#[derive(Clone, Copy)]
pub struct LicenseNotice {
    pub project: &'static str,
    pub license: &'static str,
    pub attribution: &'static str,
    pub source: &'static str,
    pub text: &'static str,
}

/// The notice for this crate, bundled with the version the host built against.
pub const NSH_ABOUT_NOTICE: LicenseNotice = LicenseNotice {
    project: "nsh-about",
    license: "MIT",
    attribution: "kosumic and nsh-about contributors",
    source: concat!(
        "https://github.com/kosumic/nsh-commons/tree/v",
        env!("CARGO_PKG_VERSION"),
        "/crates/nsh-about"
    ),
    text: include_str!("../LICENSE"),
};

const RIGHT: &str = r#"<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m6 3 5 5-5 5"/></svg>"#;
const DOWN: &str = r#"<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m3 6 5 5 5-5"/></svg>"#;

fn chevron(markup: &'static str) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .w_4()
        .h_4()
        .flex_shrink_0()
        .text_color(|| theme().muted_foreground)
        .accessibility_elements_hidden(true)
}

fn title(value: impl IntoReactive<SharedString>) -> Text {
    text(value)
        .font_family(SANS)
        .text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(|| theme().foreground)
}

/// A navigation row. The host decides where the licenses screen is presented.
pub fn licenses_entry(
    label: impl IntoReactive<SharedString>,
    on_open: impl Fn() + 'static,
) -> View {
    view().child(
        nsh_base::button()
            .min_h_12()
            .px_3()
            .py_2()
            .gap_3()
            .flex_row()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(|| theme().border)
            .bg(|| theme().card)
            .hover(|s| s.bg(|| theme().muted))
            .active(|s| s.bg(|| theme().accent))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
            .on_press(on_open)
            .child(title(label).flex_1())
            .child(chevron(RIGHT)),
    )
}

/// A scrollable list of project disclosures with attribution, a source link and
/// the complete bundled license text. Each project name identifies one notice.
pub fn licenses(
    notices: &'static [LicenseNotice],
    source_label: impl Fn(&str) -> String + Copy + 'static,
) -> nsh_core::element::Scroll {
    let open = signal(Vec::<SharedString>::new());
    let items = notices.iter().map(|notice| {
        let project = notice.project;
        let heading = accordion_trigger()
            .accessibility_label(project)
            .min_h_16()
            .px_3()
            .py_2()
            .gap_3()
            .flex_row()
            .items_center()
            .rounded_lg()
            .hover(|s| s.bg(|| theme().muted))
            .active(|s| s.bg(|| theme().accent))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
            .child(
                view()
                    .min_w_0()
                    .flex_1()
                    .gap_1()
                    .child(title(project))
                    .child(caption(notice.license)),
            )
            .child(
                when(
                    move || open.with(|v| v.iter().any(|name| name.as_str() == project)),
                    || chevron(DOWN),
                )
                .otherwise(|| chevron(RIGHT)),
            );
        let source = nsh_base::link()
            .href(Some(notice.source.into()))
            .min_h_12()
            .justify_center()
            .rounded_sm()
            .focus_visible(|s| s.outline(px(2.0)).outline_color(|| theme().ring))
            .child(
                text(move || source_label(project))
                    .font_family(SANS)
                    .text_sm()
                    .underline()
                    .text_color(|| theme().primary),
            );
        let details = view()
            .px_3()
            .pb_3()
            .gap_2()
            .child(caption(notice.attribution))
            .child(source)
            .child(
                text(notice.text)
                    .font_family(SANS)
                    .text_sm()
                    .selectable(true)
                    .text_color(|| theme().foreground),
            );
        accordion_item()
            .value(project)
            .rounded_lg()
            .border_1()
            .border_color(|| theme().border)
            .bg(|| theme().card)
            .child(accordion_header().level(2).child(heading))
            .child(accordion_panel().reveal(true).child(details))
    });
    content([accordion()
        .value(open)
        .multiple(true)
        .on_change(move |next: &Vec<SharedString>| open.set(next.clone()))
        .gap_2()
        .children(items)])
}
