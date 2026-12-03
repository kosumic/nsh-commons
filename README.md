# nsh-commons

Reusable Rust components for Native Shell 0.8 apps.

| Crate | Purpose |
| --- | --- |
| [nsh-about](crates/nsh-about) | About pages, project links, app identity and bundled open-source notices |
| [nsh-tip-jar](crates/nsh-tip-jar) | Wallet tips with selectable destinations and offline QR codes, or store tips using a host billing adapter |

Add either component to your app independently.

```toml
[dependencies]
nsh-about = { git = "https://github.com/kosumic/nsh-commons", tag = "v0.3.0" }
nsh-tip-jar = { git = "https://github.com/kosumic/nsh-commons", tag = "v0.3.0" }
```

Run `cargo test --workspace --locked` to exercise the components. The workspace is [MIT licensed](LICENSE).

[Wallet Tip Jar preview in light and dark](docs/tip-jar.png)
