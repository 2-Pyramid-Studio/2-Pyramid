# 2-Pyramid Downloads Worker

Cloudflare Worker download accelerator for GitHub Releases, exposed on the Custom Domain **`https://dl.2pyr.win`**.

## Endpoints

| Path | Purpose |
|---|---|
| `/latest` | 302 to the newest stable installer asset (resolved from GitHub `releases/latest`) |
| `/stable` | Alias of `/latest` |
| `/beta` | 302 to the newest non-draft prerelease installer (currently the Beta line) |
| `/releases/download/<tag>/<asset>` | Versioned GitHub Release asset, proxied and edge-cached |
| `/health` | Liveness / route discovery |

Examples:

```text
https://dl.2pyr.win/latest
https://dl.2pyr.win/beta
https://dl.2pyr.win/releases/download/2.210.0/2-Pyramid-Installer-2.210.0.exe
https://dl.2pyr.win/releases/download/2.210.0/2-Pyramid-Installer-2.210.0.exe.sha256
https://dl.2pyr.win/releases/download/2.210.0/update-policy.json
https://dl.2pyr.win/releases/download/2.210.0/build-info.json
```

## Design

- **Strict allow-list**: only `2-Pyramid-Studio/2-Pyramid` Release asset paths; tag and asset regex must pass. This is not an open proxy.
- **Immutable edge cache**: full versioned GETs are cached with `Cache-Control: public, max-age=31536000, immutable`. `update-policy.json` uses 300 s.
- **Range-safe**: `Range` requests bypass cache and are forwarded to GitHub, returning 206 without poisoning the cached full object.
- **Metadata cache**: `/latest` and `/beta` cache GitHub API resolution for 60 s to stay far below anonymous API limits.
- **No credentials**: public GitHub Releases only; no tokens or secrets in the Worker.

## Deploy

Requires a Cloudflare login with Workers Scripts + Workers Routes permissions on the `2pyr.win` zone.

```bash
npx wrangler deploy --config wrangler.toml
```

`wrangler.toml` declares `dl.2pyr.win` with `custom_domain = true`; Wrangler provisions the DNS record and certificate binding.

## Verify

```bash
curl -I https://dl.2pyr.win/health
curl -I https://dl.2pyr.win/latest
curl -I https://dl.2pyr.win/beta
curl -I https://dl.2pyr.win/releases/download/2.210.0/2-Pyramid-Installer-2.210.0.exe
```

The first asset request returns `x-2pyr-cache: MISS`, subsequent edge-cached requests return `HIT`. Downloaded bytes must match the release `.sha256`.
