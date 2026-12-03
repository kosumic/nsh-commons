# nsh-tip-jar

A Native Shell 0.8 implementation of [Whip’s Tip Jar](https://github.com/kosumic/whip/blob/main/docs/tip-jar.md). Mount the wallet component on direct-distribution builds, or mount the store component when the host enables in-app tips. The host owns distribution, product configuration and billing.

The section starts collapsed. Expanding it uses NSH’s native disclosure transition, which honors reduced motion. Wallet choices, their QR code and copy feedback update together. Store status changes are announced in place.

## Whip’s default wallet Tip Jar

Mount `nsh_tip_jar::tip_jar()` for the featured Whip wallets, bundled brand marks, and Whip’s light and dark colors. USDC on Base is selected first. These presets receive tips at Whip’s own addresses.

| Token | Network | Recipient |
| --- | --- | --- |
| USDC | Base | `0x5424bcf743D265BA8Ac4ACdE0d0A5DfC187eeB05` |
| USDT | Solana | `59Nqb3jEvexJV7HAwHJDMrqnipaxhN7VJbJe7C7pz7uV` |

## Custom wallet tips

```rust
use nsh_tip_jar::{Destination, WalletLabels, wallet_tip_jar};
use nsh_core::prelude::*;

fn tips(base_recipient: &'static str, solana_recipient: &'static str) -> impl IntoElement {
    wallet_tip_jar(vec![
        Destination::new("USDC", "Base", base_recipient),
        Destination::new("USDT", "Solana", solana_recipient),
    ], WalletLabels::default())
}
```

Enable the host’s clipboard capability. Supply the full recipient for each
token and network. Optional SVG token and chain marks are supplied by the host.
Each QR encodes only the displayed address. The user chooses the token and
network and confirms any transfer in their wallet.

## Store tips

```rust
use nsh_tip_jar::{PurchaseOutcome, StoreLabels, StoreProduct, store_tip_jar};
use nsh_core::prelude::*;

fn tips() -> impl IntoElement {
    store_tip_jar(StoreLabels::default(),
        // Replace these example callbacks with your store adapter.
        || async { None::<StoreProduct> },
        |_product| async { PurchaseOutcome::Cancelled })
}
```

Load a consumable on expansion and return its store ID and localized price.
A failed lookup offers retry. Report the native purchase outcome to determine
feedback. Pending and in-flight purchases disable further taps, cancellation is
silent, and a completed tip can be repeated. Screen state lasts as long as the
component is mounted. The billing adapter owns transaction reconciliation.
