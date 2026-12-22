# Cloudflared Connector for Home Assistant

Run a remotely managed Cloudflare Tunnel in Home Assistant and monitor its connection, routes and logs from the sidebar.

![The connector overview with tunnel status and edge connections](docs/screenshots/overview.png)

The panel shown uses example data.

Hostnames, origins and Access policies live in Cloudflare. The add-on holds the connector token, so you can add routes in Cloudflare without reconfiguring Home Assistant.

## Install

[![Add the repository to Home Assistant](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2Fheidrickla%2Fha-cloudflared-connector)

[![Open the add-on in Home Assistant](https://my.home-assistant.io/badges/supervisor_addon.svg)](https://my.home-assistant.io/redirect/supervisor_addon/?addon=76316d3c_cloudflared_connector&repository_url=https%3A%2F%2Fgithub.com%2Fheidrickla%2Fha-cloudflared-connector)

1. Add the repository with the first button, then open the add-on with the second and select Install.
2. In the Cloudflare dashboard, open Networking > Tunnels and [create a tunnel](https://developers.cloudflare.com/tunnel/get-started/#create-a-tunnel). Copy the token or the install command Cloudflare shows.
3. On the add-on's Configuration tab, paste it into Tunnel token, save, and start the add-on.
4. Add a published application route to the tunnel and configure a Cloudflare Access application for its hostname.
5. If the route points at Home Assistant itself, open the panel's Hostnames tab and make the settings it shows. Home Assistant refuses requests from the tunnel until then.

With no token set, the panel and the log say where in Zero Trust to find it. The tunnel is up when the Cloudflared panel shows four edge connections. Origins and troubleshooting: [DOCS.md](cloudflared_connector/DOCS.md).

## Requirements

- Home Assistant OS or Supervised on amd64 or aarch64.
- A remotely managed Cloudflare Tunnel and its connector token.
- The Home Assistant host can reach Cloudflare, and the connector can reach each service used in a route. Publishing an application also requires a domain in your Cloudflare account.

## Example

To serve a local site at `docs.example.com`, open your tunnel in Cloudflare and add a Published application route. Set the hostname to `docs.example.com` and Service URL to the local URL of your site, for example `http://192.0.2.10:8080`. Add the Access policy you want for the hostname. The Hostnames tab shows the hostname and origin after the connector loads the route. If a request fails, check the Log tab for the connector's message about the origin. For an HTTPS origin signed by a private CA, put the CA bundle in the app's configuration folder as `origin-ca.pem`; [DOCS.md](cloudflared_connector/DOCS.md) has the route settings.

## Options

| Option | Required | Default | Value |
|---|---|---|---|
| Tunnel token (`tunnel_token`) | yes | | The tunnel's token, or the install command that contains it |
| Log level (`loglevel`) | no | `info` | `debug`, `info`, `warn` or `error` |
| Require post-quantum key exchange (`require_post_quantum`) | no | `false` | Require hybrid key exchange and ML-DSA-44 certificate authentication (beta) at the Cloudflare edge |

## Panel

The add-on adds a Cloudflared page to the Home Assistant sidebar. It refreshes every 5 seconds.

| Tab | Shows |
|---|---|
| Overview | State, edge connections with location, protocol, round trip and bytes, requests and responses by status code, cloudflared version, connector ID, configuration version, restarts, a restart button |
| Hostnames | The public hostnames, paths and services the Zero Trust dashboard configured, as cloudflared is running them, and the settings Home Assistant needs when one points at it |
| Log | The last 300 lines cloudflared printed, filtered by level |

![Hostnames](docs/screenshots/hostnames.png)

![Log](docs/screenshots/log.png)

The screenshots show the panel's demo mode (`connector --demo`), fed with example data. [See the phone layout](docs/screenshots/mobile.png).

## Documentation

- [Origins, troubleshooting and app options](cloudflared_connector/DOCS.md)
- [Development, checks and demo mode](docs/development.md)
- [Changelog](cloudflared_connector/CHANGELOG.md)
- [MIT license](LICENSE)
