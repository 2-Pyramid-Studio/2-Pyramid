/**
 * 2-Pyramid Downloads — Cloudflare Worker download accelerator.
 *
 * Routes:
 *   GET /releases/download/<tag>/<asset>  versioned GitHub Release asset (edge cached)
 *   GET /latest                           redirect to the newest stable installer
 *   GET /beta                             redirect to the newest Beta installer
 *   GET /health                           liveness / version probe
 *
 * Security:
 *   - Only this repository's release asset path is proxied (no open proxy).
 *   - Tag and asset names are allow-listed before any upstream request.
 *   - GitHub is the origin of truth; Cloudflare Cache stores immutable versioned assets.
 */

const REPO = "2-Pyramid-Studio/2-Pyramid";
const GITHUB = `https://github.com/${REPO}`;
const API = `https://api.github.com/repos/${REPO}/releases`;
const USER_AGENT = "2pyr-downloads/1.0 (+https://2pyr.win)";
const IMMUTABLE_CACHE = "public, max-age=31536000, immutable";
const POLICY_CACHE = "public, max-age=300";
const META_CACHE = "public, max-age=60";

const TAG_RE = /^(?:(?:Stable|Safe|UnStable|Beta)-[0-9A-Za-z][0-9A-Za-z.+-]{0,80}|v?[0-9][0-9A-Za-z.+-]{0,80})$/;
const ASSET_RE = /^(?:(?:update-policy|build-info)\.json|2-Pyramid-Installer-[0-9A-Za-z][0-9A-Za-z._-]*\.(?:exe|msi|exe\.sha256|msi\.sha256|zip|msix))$/;

function json(data, status = 200, extra = {}) {
  return new Response(JSON.stringify(data, null, 2) + "\n", {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      ...extra,
    },
  });
}

function validAsset(name) {
  return typeof name === "string" && name.length <= 180 && ASSET_RE.test(name);
}

function validTag(tag) {
  return typeof tag === "string" && tag.length <= 90 && TAG_RE.test(tag);
}

function upstreamAssetUrl(tag, name) {
  return `${GITHUB}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(name)}`;
}

function cacheKeyForAsset(origin, tag, name) {
  return new Request(`${origin}/__cache/releases/${encodeURIComponent(tag)}/${encodeURIComponent(name)}`, {
    method: "GET",
  });
}

function responseHeaders(upstream, name, cacheStatus) {
  const headers = new Headers(upstream.headers);
  // Cloudflare Workers cannot return a cached response carrying these hop-by-hop headers.
  headers.delete("set-cookie");
  headers.delete("vary");
  headers.set("cache-control", name === "update-policy.json" ? POLICY_CACHE : IMMUTABLE_CACHE);
  headers.set("x-2pyr-cache", cacheStatus);
  headers.set("x-2pyr-origin", "github-releases");
  headers.set("access-control-allow-origin", "*");
  headers.set("x-content-type-options", "nosniff");
  if (!headers.has("content-disposition")) {
    headers.set("content-disposition", `attachment; filename="${name}"`);
  }
  return headers;
}

/**
 * Versioned asset proxy. Full GETs use the edge cache; Range requests bypass it so a
 * partial response can never poison the cached full object.
 */
async function handleAsset(request, ctx, url, tag, name) {
  if (request.method !== "GET" && request.method !== "HEAD") {
    return new Response("Method Not Allowed\n", {
      status: 405,
      headers: { allow: "GET, HEAD", "content-type": "text/plain; charset=utf-8" },
    });
  }
  if (!validTag(tag) || !validAsset(name)) {
    return json({ error: "invalid_release_asset_path" }, 400, { "cache-control": "no-store" });
  }

  const range = request.headers.get("range");
  const cache = caches.default;
  const cacheKey = cacheKeyForAsset(url.origin, tag, name);

  if (request.method === "GET" && !range) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const headers = new Headers(hit.headers);
      headers.set("x-2pyr-cache", "HIT");
      return new Response(hit.body, { status: hit.status, headers });
    }
  }

  const upstreamHeaders = { "user-agent": USER_AGENT };
  if (range) upstreamHeaders.range = range;
  const upstream = await fetch(upstreamAssetUrl(tag, name), {
    method: request.method,
    headers: upstreamHeaders,
    redirect: "follow",
  });

  if (!upstream.ok && upstream.status !== 206 && upstream.status !== 416) {
    return json(
      { error: "upstream_error", status: upstream.status, tag, asset: name },
      502,
      { "cache-control": "no-store" },
    );
  }

  const status = request.method === "HEAD" ? upstream.status : range ? upstream.status : 200;
  const headers = responseHeaders(upstream, name, range ? "BYPASS-RANGE" : request.method === "HEAD" ? "BYPASS-HEAD" : "MISS");
  const response = new Response(request.method === "HEAD" ? null : upstream.body, {
    status,
    statusText: upstream.statusText,
    headers,
  });

  if (request.method === "GET" && !range) {
    ctx.waitUntil(cache.put(cacheKey, response.clone()).catch((err) => {
      console.log("cache.put failed", err && err.message);
    }));
  }
  return response;
}

function pickInstaller(release) {
  if (!release || !Array.isArray(release.assets)) return null;
  return release.assets.find((asset) =>
    typeof asset.name === "string" &&
    asset.name.startsWith("2-Pyramid-Installer-") &&
    asset.name.endsWith(".exe")
  ) || null;
}

async function resolveTarget(kind, url, ctx) {
  const cache = caches.default;
  const key = new Request(`${url.origin}/__cache/meta/${kind}`, { method: "GET" });
  const cached = await cache.match(key);
  if (cached) {
    try {
      return await cached.json();
    } catch {
      // fall through to origin
    }
  }

  const endpoint = kind === "beta" ? `${API}?per_page=20` : `${API}/latest`;
  const upstream = await fetch(endpoint, {
    headers: {
      "user-agent": USER_AGENT,
      accept: "application/vnd.github+json",
      "x-github-api-version": "2022-11-28",
    },
    cf: { cacheTtl: 60, cacheEverything: true },
  });
  if (!upstream.ok) {
    throw new Error(`GitHub releases API returned ${upstream.status}`);
  }
  const payload = await upstream.json();
  let release;
  if (kind === "beta") {
    const list = Array.isArray(payload) ? payload : [];
    release = list.find((item) => item && item.prerelease === true && !item.draft && pickInstaller(item));
  } else {
    release = payload && !payload.draft && !payload.prerelease ? payload : null;
  }
  const asset = pickInstaller(release);
  if (!release || !asset || !validTag(release.tag_name) || !validAsset(asset.name)) {
    throw new Error(`no ${kind} installer asset available`);
  }
  const target = { tag: release.tag_name, name: asset.name, size: asset.size, publishedAt: release.published_at };
  const meta = new Response(JSON.stringify(target), {
    headers: { "content-type": "application/json", "cache-control": META_CACHE },
  });
  ctx.waitUntil(cache.put(key, meta).catch(() => {}));
  return target;
}

async function handleChannel(kind, request, ctx, url) {
  if (request.method !== "GET" && request.method !== "HEAD") {
    return new Response("Method Not Allowed\n", { status: 405, headers: { allow: "GET, HEAD" } });
  }
  try {
    const target = await resolveTarget(kind, url, ctx);
    const location = `${url.origin}/releases/download/${encodeURIComponent(target.tag)}/${encodeURIComponent(target.name)}`;
    return new Response(null, {
      status: 302,
      headers: {
        location,
        "cache-control": META_CACHE,
        "x-2pyr-channel": kind,
        "access-control-allow-origin": "*",
      },
    });
  } catch (err) {
    return json({ error: "release_lookup_failed", channel: kind, detail: err && err.message }, 502, {
      "cache-control": "no-store",
    });
  }
}

export default {
  async fetch(request, _env, ctx) {
    const url = new URL(request.url);
    const path = url.pathname;

    try {
      if (path === "/health") {
        return json({
          ok: true,
          service: "2pyr-downloads",
          repo: REPO,
          endpoints: { stable: "/latest", beta: "/beta", asset: "/releases/download/<tag>/<asset>" },
        });
      }
      if (path === "/") {
        return json({
          service: "2-Pyramid Downloads",
          website: "https://2pyr.win",
          latest: "/latest",
          beta: "/beta",
          assetPattern: "/releases/download/<tag>/<asset>",
        });
      }
      if (path === "/latest" || path === "/stable") return await handleChannel("stable", request, ctx, url);
      if (path === "/beta") return await handleChannel("beta", request, ctx, url);

      if (path.startsWith("/releases/download/")) {
        const rest = path.slice("/releases/download/".length).split("/");
        if (rest.length !== 2) {
          return json({ error: "expected /releases/download/<tag>/<asset>" }, 400, { "cache-control": "no-store" });
        }
        return await handleAsset(request, ctx, url, rest[0], rest[1]);
      }

      return json({ error: "not_found" }, 404, { "cache-control": "no-store" });
    } catch (err) {
      console.error("unhandled download worker error", err && err.stack || err);
      return json({ error: "worker_error" }, 500, { "cache-control": "no-store" });
    }
  },
};
