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

## Check the bundled cloudflared release

Every repository update checks the Dockerfile against [Cloudflare’s latest stable release](https://github.com/cloudflare/cloudflared/releases/latest). The local gate and CI run this online test separately from the offline tests. To run it with `curl` installed, use the same directory as above.

```sh
cargo nextest run --locked --test cloudflared_release --run-ignored only --no-tests fail --success-output immediate
```

If the version is stale, verify the Linux downloads against the published SHA-256 checksums and update these [Dockerfile](../cloudflared_connector/Dockerfile) arguments together.

| Argument | Value |
|---|---|
| `CLOUDFLARED_VERSION` | Release tag |
| `CLOUDFLARED_SHA256_AMD64` | SHA-256 of `cloudflared-linux-amd64` |
| `CLOUDFLARED_SHA256_AARCH64` | SHA-256 of `cloudflared-linux-arm64` |

Record the change in the [changelog](../cloudflared_connector/CHANGELOG.md) and rerun the check. If GitHub is unavailable or a digest is missing, retry when the release data is available. Each image build verifies its download, and CI checks the version reported by the installed binary. The add-on keeps its pinned version until you install an update.

## Preview the panel

From `cloudflared_connector/connector/`, run the connector with the built-in example fixtures.

```sh
cargo run --locked -- --demo
```

Open `http://127.0.0.1:8099/`. Demo mode uses a loopback listener and fixture data from `fixtures/demo/`. Use the theme control to switch among dark, light and Home Assistant default modes.

The shared airgap theme lives in `cloudflared_connector/connector/web/airgap-theme/`. After updating it with `theme-sync copy`, run `theme-sync check` on that directory. The artwork sources and PNG generator are in [brand/](../brand/).
