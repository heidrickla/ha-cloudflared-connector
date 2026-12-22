# Changelog

## 1.5.0 - 2026-12-22

- Show the trusted proxy settings Home Assistant needs on the Hostnames tab when a hostname points at Home Assistant.
- Update cloudflared to [2026.12.2](https://github.com/cloudflare/cloudflared/releases/tag/2026.12.2) on amd64 and aarch64. The connector now requires TLS 1.3 for edge connections. With post-quantum mode enabled, cloudflared also runs its new startup checks.

## 1.4.0 - 2026-12-17

- Name the Networking > Tunnels menu consistently in the no-token message and the option description.
- Retake the README screenshots from the demo panel.
- Mention private-CA origins in the README.

## 1.3.3 - 2026-12-11

- Verify HTTPS origins signed by a private CA with an `origin-ca.pem` bundle in the app's configuration directory.
- Add an option to require hybrid post-quantum key exchange between the connector and Cloudflare.
- Update serde_json to 1.0.157.

## 1.3.2 - 2026-12-04

- Update cloudflared to 2026.12.0 with SHA-256 pins for amd64 and aarch64.

## 1.3.1 - 2026-12-03

- Vendor airgap-theme 1.3.1: light-mode cyan reaches 4.5:1 contrast; in the Home Assistant default mode card-header notes lose their letter-spacing and tiles their tinted background.

## 1.3.0 - 2026-12-03

- The theme button cycles dark, light and Home Assistant default (airgap-theme 1.3.0) and is labelled with the theme it switches to. The default mode takes HA's colors and body font, with no glow, grid or scan sweep, and is remembered like the others.

## 1.2.4 - 2026-12-03

- The README screenshots are retaken from the panel's demo mode. The add-on itself is unchanged.

## 1.2.3 - 2026-11-25

- The panel wears the shared airgap theme (dark by default, light on the Theme button, animated background), version 1.0.0 vendored in the connector's web directory. Layout, data and controls are unchanged.

## 1.2.2 - 2026-10-30

- The image cross-compiles the connector on the build machine's own platform for the target, so an aarch64 image built on an x86 machine no longer compiles under emulation. On a Raspberry Pi the build is native as before.

## 1.2.1 - 2026-10-30

- The tunnel token option also takes the whole install command Zero Trust shows (`cloudflared service install <token>` or `... run --token <token>`); the add-on uses the token in it.
- With no token set, the panel and the log say where in Zero Trust to find it.
- The image builds from Home Assistant's multi-architecture base image named in the Dockerfile; `build.yaml` is gone. The base image is the same 3.24 image as before.
- `config.yaml` leaves the Supervisor's defaults implicit and drops the deprecated `advanced` key.

## 1.2.0 - 2026-10-29

- A management panel in the Home Assistant sidebar (ingress): connection state, each edge connection with its location, protocol and round trip, request and response counts, the public hostnames the dashboard configured, the cloudflared log, and a restart button.
- The add-on's process is `connector`, a Rust binary that runs cloudflared as its child, restarts it with backoff when it exits, and stops it with the add-on. The tunnel token still reaches cloudflared only through `TUNNEL_TOKEN`. cloudflared's output reaches the add-on log unchanged.
- The image is built in two stages; the connector is compiled at install for the machine's architecture. `run.sh` is gone.

## 1.1.6 - 2026-10-26

- cloudflared 2026.10.4, SHA-256 verified per architecture at build. Updating the add-on rebuilds it with the new binary.

## 1.1.5 - 2026-09-29

- Base image `ghcr.io/home-assistant/{arch}-base:3.24` (Alpine 3.24), from 3.21.

## 1.1.4 - 2026-09-29

- cloudflared 2026.9.3, SHA-256 verified per architecture at build.

## 1.1.3 - 2026-09-15

- Documentation and comments cut to facts.

## 1.1.2 - 2026-09-15

- Set `pipefail` for the checksum verification pipeline (hadolint DL4006).
- Document why `BUILD_FROM` cannot be tagged inline (hadolint DL3006).

## 1.1.1 - 2026-09-15

- Add an AppArmor profile. Security rating 8.
- cloudflared runs in the add-on's own profile, not a child profile: the child transition segfaults the static Go binary on Home Assistant OS.

## 1.1.0 - 2026-09-15

- Drop host networking. Origins are reached over Home Assistant's internal network by hostname or LAN address.
- Pin cloudflared to 2026.9.1, SHA-256 verified per architecture at build.
- Pin the base images in `build.yaml`.
- Add `DOCS.md`, option translations and OCI image labels.

## 1.0.2 - 2026-09-15

- Maintainer's artwork for `icon.png` and `logo.png`.

## 1.0.1 - 2026-09-15

- Add `icon.png` and `logo.png`.

## 1.0.0 - 2026-09-15

- First release. Runs the connector for a dashboard-managed tunnel from the `tunnel_token` option, passed via `TUNNEL_TOKEN`.
