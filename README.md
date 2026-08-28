# e4mc-quiclime (Custom Relay Fork)

Fork of [e4mc-quiclime](https://github.com/vgskye/e4mc-quiclime) — the relay server for e4mc.

## Changes from upstream

- **Player ACL (whitelist/blacklist)** — control who can connect through the relay by Minecraft username, supporting both online and offline accounts

## Setup

Requires a domain with a wildcard DNS record and a wildcard TLS certificate.

```bash
cargo build --release
```

### Environment variables

| Variable | Description | Example |
|---|---|---|
| `QUICLIME_CERT_PATH` | TLS certificate (PEM) | `/etc/letsencrypt/live/example.com/fullchain.pem` |
| `QUICLIME_KEY_PATH` | TLS private key (PEM) | `/etc/letsencrypt/live/example.com/privkey.pem` |
| `QUICLIME_BASE_DOMAIN` | Base domain for subdomain routing | `relay.example.com` |
| `QUICLIME_BIND_ADDR_QUIC` | QUIC listener (UDP) | `0.0.0.0:25575` |
| `QUICLIME_BIND_ADDR_MC` | Minecraft TCP listener | `0.0.0.0:25565` |
| `QUICLIME_BIND_ADDR_WEB` | HTTP control/metrics listener | `127.0.0.1:8080` |

### Firewall

Open UDP `25575` (QUIC) and TCP `25565` (Minecraft). Keep the web port internal.

## Player whitelist/blacklist

Create `whitelist.txt` and/or `blacklist.txt` in the working directory where the relay runs. One username per line, case-insensitive.

```
PlayerOne
PlayerTwo
# comments are supported
```

**Modes:**

- **Whitelist only** — only listed players can connect
- **Blacklist only** — everyone except listed players can connect
- **Both** — blacklist is checked first (deny wins), then whitelist
- **Neither** — everyone can connect (same as upstream)

Files are re-read on each connection, so no restart is needed to update the lists.

## Related repositories

- [e4mc mod](https://github.com/Ctrl-Creeper/e4mc-minecraft-architectury) — client-side mod fork
- Upstream: [vgskye/e4mc-quiclime](https://github.com/vgskye/e4mc-quiclime)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE)
