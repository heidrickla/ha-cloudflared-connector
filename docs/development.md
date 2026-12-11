# Developing Cloudflared Connector

The add-on builds the Rust connector in `cloudflared_connector/connector/` for amd64 and aarch64. Its Dockerfile pins the cloudflared binary and verifies its SHA-256 digest at build. The connector supervises the cloudflared child process, collects its status and serves the Home Assistant ingress panel. The add-on uses AppArmor and runs without host networking.

## Checks

Run the Rust checks from `cloudflared_connector/connector/`. Use the Rust toolchain and cargo subcommand versions in [Lint and build](../.github/workflows/lint.yml).

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo nextest run --locked
cargo deny check
```

The workflow also runs yamllint, hadolint and the Home Assistant add-on linter, and builds the image for both supported architectures. [The repository gates](../gates.toml) contain the local Rust checks.

## Preview the panel

From `cloudflared_connector/connector/`, run the connector with the built-in example fixtures.

```sh
cargo run --locked -- --demo
```

Open `http://127.0.0.1:8099/`. Demo mode uses a loopback listener and fixture data from `fixtures/demo/`. Use the theme control to switch among dark, light and Home Assistant default modes.

The shared airgap theme lives in `cloudflared_connector/connector/web/airgap-theme/`. After updating it with `theme-sync copy`, run `theme-sync check` on that directory. The artwork sources and PNG generator are in [brand/](../brand/).
