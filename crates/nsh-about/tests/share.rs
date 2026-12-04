use nsh_about::{QrError, ShareOutcome, ShareRequest, content, share_app};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{ColorScheme, EngineConfig, Environment, Points, Root, Size};
use nsh_testing::Headless;
use std::cell::RefCell;

const URL: &str = "https://example.org/install?platform=all&source=about";

fn share_message(outcome: ShareOutcome) -> String {
    match outcome {
        ShareOutcome::Shared => "App shared",
        ShareOutcome::Cancelled => "",
        ShareOutcome::Unavailable => "Sharing is unavailable on this device",
        _ => "Could not share app",
    }
    .into()
}

#[component]
fn Sample() -> impl IntoElement {
    let calls = signal(0_u32);
    content([
        share_app(URL, "Share app", "Install app QR code")
            .unwrap()
            .with_share(
                "Share app",
                move |request: ShareRequest| {
                    assert_eq!(request.url.as_str(), URL);
                    let next = calls.get_untracked() + 1;
                    calls.set(next);
                    async move {
                        match next {
                            1 => ShareOutcome::Shared,
                            2 => ShareOutcome::Cancelled,
                            3 => ShareOutcome::Failed,
                            _ => ShareOutcome::Unavailable,
                        }
                    }
                },
                share_message,
            )
            .into_element(),
        text(move || format!("Share requests: {}", calls.get())).into_element(),
    ])
}

#[test]
fn sharing_section_has_one_button_and_uses_the_link_destination() -> Result<(), String> {
    let mut app =
        Headless::start(EngineConfig::new(Root::of::<Sample>())).map_err(|e| e.to_string())?;
    app.wait_for("label:Install app QR code")?;
    assert!(!app.shows("role:button[Copy app link]"));
    app.press(&format!("role:link[{URL}]"))?;
    assert_eq!(
        app.screen().opened_urls().last().map(String::as_str),
        Some(URL)
    );
    app.press("role:button[Share app]")?;
    app.wait_for("App shared")?;
    app.press("role:button[Share app]")?;
    app.wait_for("Share requests: 2")?;
    assert!(!app.shows("App shared"));
    assert!(!app.shows("Could not share app"));
    app.press("role:button[Share app]")?;
    app.wait_for("Could not share app")?;
    app.press("role:button[Share app]")?;
    app.wait_for("Sharing is unavailable on this device")?;
    assert!(app.screen().enabled("role:button[Share app]")?);
    assert_eq!(app.screen().clipboard(), None);
    Ok(())
}

#[test]
fn keyboard_traverses_from_install_link_to_share_app() -> Result<(), String> {
    let mut config = EngineConfig::new(Root::of::<Sample>());
    config.environment = Environment {
        os: Os::Android,
        idiom: Idiom::Phone,
        ..Environment::default()
    };
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("label:Install app QR code")?;
    app.set_environment("keyboard navigation", |env| {
        env.os = Os::Linux;
        env.idiom = Idiom::Desktop;
    })?;
    app.press_key("tab")?;
    app.press_key("return")?;
    assert_eq!(
        app.screen().opened_urls().last().map(String::as_str),
        Some(URL)
    );
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("App shared")?;
    Ok(())
}

#[component]
fn Pending() -> impl IntoElement {
    let (sender, receiver) = futures_channel::oneshot::channel();
    let sender = RefCell::new(Some(sender));
    let receiver = RefCell::new(Some(receiver));
    let calls = signal(0_u32);
    content([
        share_app(URL, "Share app", "Install app QR code")
            .unwrap()
            .with_share(
                "Share app",
                move |_| {
                    calls.update(|value| *value += 1);
                    let receiver = receiver.borrow_mut().take().expect("one pending request");
                    async move { receiver.await.unwrap() }
                },
                share_message,
            )
            .into_element(),
        nsh_base::button()
            .on_press(move || {
                sender
                    .borrow_mut()
                    .take()
                    .unwrap()
                    .send(ShareOutcome::Shared)
                    .unwrap();
            })
            .child(text("Complete share"))
            .into_element(),
        text(move || format!("Share requests: {}", calls.get())).into_element(),
    ])
}

#[test]
fn pending_share_is_disabled_until_the_host_confirms() -> Result<(), String> {
    let mut app =
        Headless::start(EngineConfig::new(Root::of::<Pending>())).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Share app]")?;
    app.press("role:button[Share app]")?;
    app.wait_for("Share requests: 1")?;
    assert!(!app.screen().enabled("role:button[Share app]")?);
    assert!(!app.shows("App shared"));
    app.press("role:button[Complete share]")?;
    app.wait_for("App shared")?;
    assert!(app.screen().enabled("role:button[Share app]")?);
    assert!(app.shows("Share requests: 1"));
    Ok(())
}

#[component]
fn Localized() -> impl IntoElement {
    let chinese = signal(false);
    content([
        nsh_base::button()
            .on_press(move || chinese.set(true))
            .child(text("Chinese"))
            .into_element(),
        share_app(
            URL,
            move || {
                if chinese.get() {
                    "分享应用"
                } else {
                    "Share app"
                }
            },
            move || {
                if chinese.get() {
                    "应用安装二维码"
                } else {
                    "Install app QR code"
                }
            },
        )
        .unwrap()
        .with_share(
            move || {
                if chinese.get() {
                    "分享应用"
                } else {
                    "Share app"
                }
            },
            |_| async { ShareOutcome::Unavailable },
            share_message,
        )
        .into_element(),
    ])
}

#[test]
fn labels_react_and_controls_fit_a_narrow_phone_with_large_text() -> Result<(), String> {
    for color_scheme in [ColorScheme::Light, ColorScheme::Dark] {
        let mut config = EngineConfig::new(Root::of::<Localized>());
        config.viewport = Size::new(Points(320.0), Points(900.0));
        config.environment = Environment {
            os: Os::Android,
            idiom: Idiom::Phone,
            color_scheme,
            font_scale: 1.5,
            reduce_motion: true,
            ..Environment::default()
        };
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        app.wait_for("role:button[Share app]")?;
        app.press("role:button[Chinese]")?;
        app.wait_for("label:应用安装二维码")?;
        assert!(!app.shows("role:button[Share app]"));
        for selector in [
            "label:应用安装二维码",
            "role:button[分享应用]",
            &format!("role:link[{URL}]"),
        ] {
            let bounds = app
                .screen()
                .layout(selector)?
                .expect("sharing control")
                .bounds;
            assert!(bounds.origin.x >= Points(0.0), "{selector}: {bounds:?}");
            assert!(
                bounds.origin.x + bounds.size.width <= Points(320.0),
                "{selector}: {bounds:?}"
            );
            assert!(bounds.size.height >= Points(48.0), "{selector}: {bounds:?}");
            if selector.starts_with("label:") {
                assert!((bounds.size.width.0 - bounds.size.height.0).abs() < 1.0);
            }
        }
        app.press("role:button[分享应用]")?;
        app.wait_for("Sharing is unavailable on this device")?;
    }
    Ok(())
}

#[test]
fn oversized_destination_returns_an_encoding_error() {
    assert!(matches!(
        share_app("a".repeat(10_000), "Share", "QR"),
        Err(QrError::DataTooLong)
    ));
}
