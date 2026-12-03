use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;
use nsh_tip_jar::*;
use std::cell::Cell;
use std::rc::Rc;

#[component]
fn Wallet() -> impl IntoElement {
    wallet_tip_jar(
        vec![
            Destination::new("USDC", "Base", "demo-base-recipient"),
            Destination::new("USDT", "Solana", "demo-solana-recipient"),
        ],
        WalletLabels::default(),
    )
}

#[test]
fn selecting_a_destination_changes_instructions_address_and_clipboard() -> Result<(), String> {
    let mut app =
        Headless::start(EngineConfig::new(Root::of::<Wallet>())).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Tip jar]")?;
    app.press("role:button[Tip jar]")?;
    app.wait_for("Send USDC on Base to this address.")?;
    app.press("role:button[Copy address]")?;
    app.wait_for("Copy requested.")?;
    assert_eq!(app.screen().clipboard(), Some("demo-base-recipient"));
    app.press("role:radio[USDT · Solana]")?;
    app.wait_for("Send USDT on Solana to this address.")?;
    assert!(!app.shows("Copy requested."));
    assert!(!app.shows("demo-base-recipient"));
    app.press("role:button[Copy address]")?;
    app.wait_for("Copy requested.")?;
    assert_eq!(app.screen().clipboard(), Some("demo-solana-recipient"));
    Ok(())
}

#[component]
fn Store() -> impl IntoElement {
    let lookups = Rc::new(Cell::new(0));
    let purchases = Rc::new(Cell::new(0));
    store_tip_jar(
        StoreLabels::default(),
        move || {
            let previous = lookups.replace(lookups.get() + 1);
            async move {
                (previous > 0).then(|| StoreProduct {
                    id: "sample-tip".into(),
                    localized_price: "¥750".into(),
                })
            }
        },
        move |product| {
            assert_eq!(product.id, "sample-tip");
            let result = [
                PurchaseOutcome::Cancelled,
                PurchaseOutcome::Failed,
                PurchaseOutcome::Purchased,
                PurchaseOutcome::Pending,
            ][purchases.get()];
            purchases.set(purchases.get() + 1);
            async move { result }
        },
    )
}

#[test]
fn store_tips_retry_lookup_and_only_thank_for_confirmed_purchases() -> Result<(), String> {
    let mut app =
        Headless::start(EngineConfig::new(Root::of::<Store>())).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Tip jar]")?;
    app.press("role:button[Tip jar]")?;
    app.wait_for("Store tips are unavailable.")?;
    app.press("role:button[Retry]")?;
    let buy = "role:button[Leave a ¥750 tip]";
    app.wait_for(buy)?;
    app.press(buy)?;
    app.wait_for(buy)?;
    assert!(!app.shows("Thank you for your tip!"));
    app.press(buy)?;
    app.wait_for("Check your store purchase history before trying again.")?;
    app.press(buy)?;
    app.wait_for("Thank you for your tip!")?;
    app.press(buy)?;
    app.wait_for("Your payment is pending.")?;
    assert!(!app.screen().enabled(buy)?);
    app.press("role:button[Tip jar]")?;
    app.press("role:button[Tip jar]")?;
    app.wait_for("Your payment is pending.")?;
    assert!(!app.screen().enabled(buy)?);
    Ok(())
}

#[component]
fn DelayedStore() -> impl IntoElement {
    use futures_channel::oneshot;
    use std::cell::RefCell;
    let (tx, rx) = oneshot::channel();
    let sender = RefCell::new(Some(tx));
    let receiver = RefCell::new(Some(rx));
    view()
        .child(store_tip_jar(
            StoreLabels::default(),
            || async {
                Some(StoreProduct {
                    id: "tip".into(),
                    localized_price: "$2".into(),
                })
            },
            move |_| {
                let rx = receiver
                    .borrow_mut()
                    .take()
                    .expect("only one store request");
                async move { rx.await.expect("store confirms") }
            },
        ))
        .child(
            nsh_base::button()
                .on_press(move || {
                    sender
                        .borrow_mut()
                        .take()
                        .unwrap()
                        .send(PurchaseOutcome::Purchased)
                        .ok();
                })
                .child(text("Confirm test purchase")),
        )
}

#[test]
fn collapsing_during_checkout_keeps_the_pending_store_request() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(Root::of::<DelayedStore>()))
        .map_err(|e| e.to_string())?;
    app.wait_for("role:button[Tip jar]")?;
    app.press("role:button[Tip jar]")?;
    app.wait_for("role:button[Leave a $2 tip]")?;
    app.press("role:button[Leave a $2 tip]")?;
    app.wait_for("role:button[Waiting for the store…]")?;
    assert!(
        !app.screen()
            .enabled("role:button[Waiting for the store…]")?
    );
    app.press("role:button[Tip jar]")?;
    app.wait_for_gone(
        "role:button[Waiting for the store…]",
        std::time::Duration::from_secs(2),
    )?;
    app.press("role:button[Confirm test purchase]")?;
    app.press("role:button[Tip jar]")?;
    app.wait_for("Thank you for your tip!")?;
    assert!(app.screen().enabled("role:button[Leave a $2 tip]")?);
    Ok(())
}

#[component]
fn DefaultWallet() -> impl IntoElement {
    tip_jar()
}

#[test]
fn default_wallet_displays_and_copies_whips_recipient_for_each_network() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(Root::of::<DefaultWallet>()))
        .map_err(|e| e.to_string())?;
    app.wait_for("role:button[Tip jar]")?;
    app.press("role:button[Tip jar]")?;
    for (network, address) in [
        ("USDC on Base", "0x5424bcf743D265BA8Ac4ACdE0d0A5DfC187eeB05"),
        (
            "USDT on Solana",
            "59Nqb3jEvexJV7HAwHJDMrqnipaxhN7VJbJe7C7pz7uV",
        ),
    ] {
        if network == "USDT on Solana" {
            app.press("role:radio[USDT · Solana]")?;
        }
        app.wait_for(network)?;
        app.wait_for(address)?;
        assert!(!app.shows("Copy requested."));
        app.press("role:button[Copy wallet address]")?;
        app.wait_for("Copy requested.")?;
        assert_eq!(app.screen().clipboard(), Some(address));
    }
    Ok(())
}
