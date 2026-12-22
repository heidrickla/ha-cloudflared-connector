# Cloudflared Connector

Runs the connector for a Cloudflare Tunnel configured in the Zero Trust dashboard. Hostnames, origins and Access policies are set in Cloudflare. The add-on stores the connector token and can read a public CA bundle for private HTTPS origins.

## Setup

1. In the Cloudflare dashboard, open Networking > Tunnels and [create a tunnel](https://developers.cloudflare.com/tunnel/get-started/#create-a-tunnel). Copy the token or the install command Cloudflare shows.
2. Add a public hostname to the tunnel, origin per the table below.
3. Add a Cloudflare Access application for that hostname. Without one the service is on the open internet.
4. Paste it into Tunnel token on the Configuration tab, save, and start the add-on.

Up when the Cloudflared panel shows four edge connections and Zero Trust reports the tunnel Healthy. The add-on runs the connector itself, so nothing from the install command is run; only its token is used.

## Panel

Cloudflared in the sidebar, or Open Web UI on this page. Only Home Assistant's ingress proxy reaches it.

| Tab | Shows |
|---|---|
| Overview | State; each edge connection with its Cloudflare location, protocol, round trip and bytes; requests, origin errors and responses by status code; cloudflared version, connector ID, configuration version, log level, restarts |
| Hostnames | Public hostnames, paths and services from the Zero Trust dashboard, as cloudflared is running them; the catch-all service last; the settings Home Assistant needs when a hostname points at it |
| Log | The last 300 lines cloudflared printed, filtered by level |

Restart cloudflared (Overview, Connector card) asks for a second click. It drops every connection through the tunnel for a few seconds.

![Overview](https://raw.githubusercontent.com/heidrickla/ha-cloudflared-connector/main/docs/screenshots/overview.png)

![Hostnames](https://raw.githubusercontent.com/heidrickla/ha-cloudflared-connector/main/docs/screenshots/hostnames.png)

![Log](https://raw.githubusercontent.com/heidrickla/ha-cloudflared-connector/main/docs/screenshots/log.png)

Hostnames are edited in Zero Trust, not here.

## Options

| Option | Required | Default | Values |
|---|---|---|---|
| `tunnel_token` | yes | | Connector token from Zero Trust, or the install command that contains it |
| `loglevel` | no | `info` | `debug`, `info`, `warn`, `error` |
| `require_post_quantum` | no | `false` | Require hybrid key exchange and ML-DSA-44 certificate authentication (beta) at the Cloudflare edge |

Starting with cloudflared 2026.12.2, [Cloudflare's post-quantum option](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/configure-tunnels/run-parameters/#post-quantum) also checks post-quantum signatures on the tunnel server's certificate. The setting is off by default.

Save and restart the add-on to apply the setting. Check that all four edge connections register and your published routes respond. If the tunnel cannot connect with the requirement enabled, turn it off and restart the add-on to restore Cloudflare's automatic fallback. The origin TLS settings control the separate connection from the connector to each origin.

## Origins

The add-on uses Home Assistant's internal network, not host networking.

| Target | Origin |
|---|---|
| Home Assistant | `http://homeassistant:<port>`, with the server port from Settings > System > Network. It is `8123` before Home Assistant 2026.8 and `80` on a Home Assistant OS installed since. |
| Another add-on | `http://<slug with dashes>:<container port>` |
| LAN service | `http://<address>:<port>` |

### Home Assistant as the origin

Home Assistant answers `400: Bad Request` to requests from a proxy it does not trust. When a hostname points at Home Assistant, the Hostnames tab shows these settings with the values filled in.

1. In Home Assistant, open Settings > System > Network and find HTTP server.
2. Turn on Trust X-Forwarded-For and add `172.30.33.0/24`, the network add-ons run on, to Trusted proxies.
3. Save. Home Assistant restarts and asks you to confirm the new settings; without a confirmation within 5 minutes it goes back to the old ones.

Before Home Assistant 2026.8 the settings are in `configuration.yaml`, and Home Assistant needs a restart after the edit. Later versions import that block once and then ignore it.

```yaml
http:
  use_x_forwarded_for: true
  trusted_proxies:
    - 172.30.33.0/24
```

The tab recognizes port 8123 on any host, and the name `homeassistant` on port 80 or 443. The same settings apply if your Home Assistant uses another port. See [Home Assistant's documentation](https://www.home-assistant.io/integrations/http/#reverse-proxies).

### Private certificate authority

For an HTTPS origin signed by a private CA, put the public PEM CA bundle in this add-on's configuration folder as `origin-ca.pem`. In the route's TLS settings in Zero Trust, set CA Pool to `/config/origin-ca.pem`, set Origin Server Name to a name on the origin's certificate, and leave Disable TLS Certificate Verification off. Use the CA certificate alone. For origins signed by a publicly trusted CA, leave CA Pool empty.

## Security

- Token reaches cloudflared through `TUNNEL_TOKEN`, not the command line. The panel never shows it.
- The connector runs cloudflared as its child and starts it again with backoff, 1 s up to 60 s, if it exits.
- cloudflared's metrics and readiness endpoints listen on `127.0.0.1:20241` inside the container only.
- No host networking. AppArmor profile. Security rating 8.
- cloudflared pinned to one release, SHA-256 verified per architecture at build.
- To rotate a leaked token: recreate the tunnel token in Zero Trust, then update the option.

## Troubleshooting

| Symptom | What to check |
|---|---|
| `Unauthorized`, invalid token | Token mistyped, or its tunnel was deleted |
| Cloudflare error 1033 | No connector connected; check the add-on is running |
| `400: Bad Request` from Home Assistant | Home Assistant does not trust the tunnel yet; see [Home Assistant as the origin](#home-assistant-as-the-origin) |
| 502 | Origin unreachable from the add-on; see Origins |
| No registered connections | Set `loglevel` to `debug` and re-read the Log tab |
| `Application error 0x0 (remote)` on one connection | Look for `Registered tunnel connection` with the same `connIndex`. If Overview returns to four connections and your sites respond, the connector has already recovered. Check persistent drops or rising request errors. |
| `Your version … is outdated` | Compare the cloudflared version in Overview with the version in the app changelog. The app bundles cloudflared. Install an app update that includes the newer binary. Restarting the same build keeps the old binary. |
