# nsh-commons

Reusable Rust components for Native Shell 0.8 apps.

| Crate | Purpose |
| --- | --- |
| [nsh-about](crates/nsh-about) | About pages, project links, app identity, offline install QR codes, host-adapted sharing and bundled open-source notices |
| [nsh-tip-jar](crates/nsh-tip-jar) | Wallet tips with selectable destinations and offline QR codes, or store tips using a host billing adapter |

Add either component to your app independently.

```toml
[dependencies]
nsh-about = { git = "https://github.com/kosumic/nsh-commons", tag = "v0.3.0" }
nsh-tip-jar = { git = "https://github.com/kosumic/nsh-commons", tag = "v0.3.1" }
```

Run `cargo test --workspace --locked` to exercise the components. The workspace is [MIT licensed](LICENSE).

[Wallet Tip Jar preview in light and dark](docs/tip-jar.png)

## Mobile store submissions

The composite actions under `actions/` accept files built and signed by the caller.
Pin each action to a full commit SHA and pass secrets from the app's GitHub environment.

- `actions/google-play` runs on Linux with Java and the JDK signing tools. It checks the AAB's package, version code, signature and R8 mapping before submitting to the configured closed track.
- `actions/app-store` runs on macOS with the Native Shell store CLI and the app's `nsh.json` in the working directory. It submits a signed IPA to TestFlight or to App Review with manual release. The caller can select a TestFlight group and supply its encryption declaration.
