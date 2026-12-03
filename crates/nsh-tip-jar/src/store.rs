use super::{action, caption, section};
use nsh_core::prelude::*;
use std::future::Future;

/// The product and localized price supplied by the store catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreProduct {
    pub id: String,
    pub localized_price: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurchaseOutcome {
    Purchased,
    Cancelled,
    Pending,
    Failed,
}

/// User-facing copy. Replace the defaults for the host's active language.
#[derive(Clone, Copy)]
pub struct StoreLabels {
    pub title: &'static str,
    pub description: &'static str,
    pub optional: &'static str,
    pub loading: &'static str,
    pub unavailable: &'static str,
    pub retry: &'static str,
    pub purchase: fn(&str) -> String,
    pub purchasing: &'static str,
    pub thanks: &'static str,
    pub pending: &'static str,
    pub failed: &'static str,
}

impl Default for StoreLabels {
    fn default() -> Self {
        Self {
            title: "Tip jar",
            description: "Support development",
            optional: "Tips are optional, one-time purchases.",
            loading: "Loading store price…",
            unavailable: "Store tips are unavailable.",
            retry: "Retry",
            purchase: |price| format!("Leave a {price} tip"),
            purchasing: "Waiting for the store…",
            thanks: "Thank you for your tip!",
            pending: "Your payment is pending.",
            failed: "Check your store purchase history before trying again.",
        }
    }
}

/// The host supplies catalog and purchase futures. Only a store-confirmed
/// purchase shows the thank-you. Requests are guarded synchronously on press.
pub fn store_tip_jar<L, P>(
    labels: StoreLabels,
    load: impl Fn() -> L + 'static,
    purchase: impl Fn(StoreProduct) -> P + 'static,
) -> View
where
    L: Future<Output = Option<StoreProduct>> + 'static,
    P: Future<Output = PurchaseOutcome> + 'static,
{
    // Billing tasks belong to the mounted Tip Jar, including while its panel is closed.
    let owner = nsh_core::element::Owner::current();
    let product = signal(None::<StoreProduct>);
    let loading = signal(false);
    let purchasing = signal(false);
    let outcome = signal(None::<PurchaseOutcome>);
    let reload = stored(load);
    let load_product = move || {
        if loading.get_untracked() || product.with(|p| p.is_some()) {
            return;
        }
        loading.set(true);
        let request = reload.with(|f| f());
        owner.run(|| {
            spawn(async move {
                let item = request
                    .await
                    .filter(|p| !p.id.is_empty() && !p.localized_price.is_empty());
                batch(|| {
                    product.set(item);
                    loading.set(false);
                });
            })
        });
    };
    let buy = move || {
        if purchasing.get_untracked() || outcome.get_untracked() == Some(PurchaseOutcome::Pending) {
            return;
        }
        let Some(item) = product.get_untracked() else {
            return;
        };
        purchasing.set(true);
        outcome.set(None);
        let request = purchase(item);
        owner.run(|| {
            spawn(async move {
                let result = request.await;
                batch(|| {
                    outcome.set(Some(result));
                    purchasing.set(false);
                });
            })
        });
    };
    let buy = stored(buy);
    let body = view()
        .child(caption(labels.optional))
        .child(
            when(move || loading.get(), move || caption(labels.loading)).otherwise(move || {
                when(
                    move || product.with(|p| p.is_some()),
                    move || {
                        action(move || {
                            if purchasing.get() {
                                labels.purchasing.to_owned()
                            } else {
                                product.with(|p| {
                                    p.as_ref()
                                        .map(|p| (labels.purchase)(&p.localized_price))
                                        .unwrap_or_default()
                                })
                            }
                        })
                        .disabled(move || {
                            purchasing.get() || outcome.get() == Some(PurchaseOutcome::Pending)
                        })
                        .on_press(move || buy.with(|f| f()))
                    },
                )
                .otherwise(move || {
                    view()
                        .gap_2()
                        .child(caption(labels.unavailable))
                        .child(action(labels.retry).on_press(load_product))
                })
            }),
        )
        .child(when(
            move || {
                matches!(
                    outcome.get(),
                    Some(
                        PurchaseOutcome::Purchased
                            | PurchaseOutcome::Pending
                            | PurchaseOutcome::Failed
                    )
                )
            },
            move || {
                caption(move || match outcome.get() {
                    Some(PurchaseOutcome::Purchased) => labels.thanks,
                    Some(PurchaseOutcome::Pending) => labels.pending,
                    Some(PurchaseOutcome::Failed) => labels.failed,
                    _ => "",
                })
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
            },
        ));
    section(
        labels.title,
        labels.description,
        load_product,
        body,
        nsh_base::theme,
    )
}
