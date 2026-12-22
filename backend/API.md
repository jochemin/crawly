# Crawly v2 API

Public JSON API for third-party consumers. All endpoints are `GET` and return `200` with JSON unless noted otherwise. When there is no data yet, endpoints return zeroed/empty payloads instead of errors. Statistics are refreshed every 60 seconds and served from cache.

Base URL: `http://<host>:3000`

---

## `GET /api/v2/features`

Same data as `/api/stats/health` plus two extra counts of incoming nodes:

- `services.network_limited`: incoming nodes announcing the `NETWORK_LIMITED` service flag (blocks-only relay support).
- `relay_false`: incoming nodes that announced `relay = false` (blocks-only nodes).

No parameters.

```json
{
  "listening_nodes": 12345,
  "services": {
    "full_archive": 10000,
    "pruned": 1500,
    "witness": 9000,
    "compact_filters": 200,
    "bloom": 50,
    "p2p_v2": 300,
    "network_limited": 1600
  },
  "v2_transport_share": 2.4,
  "tip_height": 870000,
  "sync": {
    "synced": 11000,
    "behind_1_144": 800,
    "behind_145_1008": 300,
    "far_behind": 100,
    "ahead_or_invalid": 45
  },
  "protocol_versions": [
    { "version": 70016, "nodes": 8000 },
    { "version": 70015, "nodes": 3000 }
  ],
  "relay_false": 120
}
```

---

## `GET /api/v2/software`

Software/client breakdown of reachable (incoming) nodes, derived from user agents.

No parameters.

```json
{
  "reachable": 12345,
  "clients": [
    { "client": "Bitcoin Core", "nodes": 10000, "share": 81.0 },
    { "client": "Bitcoin Knots", "nodes": 1500, "share": 12.1 }
  ],
  "versions": [
    { "client": "Bitcoin Core", "version": "30.0.0", "nodes": 6000, "share": 48.6 }
  ],
  "core_latest_major": 30,
  "core_majors": [
    { "major": 30, "nodes": 6000, "share": 60.0 },
    { "major": 29, "nodes": 3000, "share": 30.0 }
  ],
  "core_eol_nodes": 800,
  "core_eol_share": 6.5,
  "updated_at": "2026-12-15T10:00:00+00:00"
}
```

Notes: `versions` is capped at the 25 most-used client/version pairs; `core_majors` at the 10 highest majors; `share` values are percentages rounded to one decimal. `core_eol_nodes` counts Bitcoin Core nodes on majors older than `core_latest_major - 2` (no longer patched).

---

## `GET /api/v2/decentralization`

Geographic and provider decentralization metrics over geolocated incoming nodes (IPv4/IPv6 with country and ASN).

No parameters.

```json
{
  "geolocated": 11000,
  "reachable": 12345,
  "anonymous_share": 4.2,
  "countries": [
    { "country": "US", "nodes": 3000, "share": 27.3 }
  ],
  "providers": [
    { "asn": "16509", "isp": "Amazon", "nodes": 1200, "share": 10.9, "hosting": true }
  ],
  "nakamoto_country": 12,
  "nakamoto_asn": 8,
  "hhi_asn": 420.5,
  "hosting_share": 55.0,
  "residential_share": 45.0,
  "updated_at": "2026-12-15T10:00:00+00:00"
}
```

Notes: `countries` contains all countries; `providers` the top 30 ASNs. `anonymous_share` is the percentage of reachable nodes on hidden networks (onion/i2p/cjdns/yggdrasil). `hosting` marks ASNs classified as datacenter/hosting providers. `residential_share = 100 - hosting_share`.

---

## `GET /api/v2/clusters`

Suspected Sybil clusters: groups of 5 or more incoming IPv4/IPv6 nodes sharing network prefix (IPv4 /24, IPv6 /48), identical user agent and identical service flags.

No parameters.

```json
{
  "clusters": [
    {
      "prefix": "203.0.113.0/24",
      "soft": "/Satoshi:30.0.0/",
      "services": ["NETWORK", "WITNESS"],
      "nodes": 42,
      "asn": "16509",
      "isp": "Amazon",
      "country": "US"
    }
  ],
  "nodes_in_clusters": 120,
  "cluster_count": 4,
  "reachable": 12345,
  "estimated_operators": 12229,
  "updated_at": "2026-12-15T10:00:00+00:00"
}
```

Notes: `clusters` is capped at the 50 largest. `estimated_operators` counts each cluster as a single operator. `asn`/`isp`/`country` are the most common values in the cluster (may be `null`).

---

## `GET /api/v2/node/{address}`

Detail of a single node, including its uptime history and cluster membership.

Path parameter: `address` — node address (IP, `.onion`, `.b32.i2p`; bracketed IPv6 with port also accepted).

```json
{
  "address": "203.0.113.5:8333",
  "soft": "/Satoshi:30.0.0/",
  "country": "US",
  "city": "Ashburn",
  "isp": "Amazon",
  "detected": "2026-12-15T09:00:00+00:00",
  "added": "2026-11-01T12:00:00+00:00",
  "incoming": true,
  "network": "ipv4",
  "port": 8333,
  "services": ["NETWORK", "WITNESS"],
  "protocol_version": 70016,
  "start_height": 869950,
  "relay": true,
  "reliability_score": 100,
  "consecutive_failures": 0,
  "asn": "16509",
  "region": "VA",
  "latitude": 39.04,
  "longitude": -77.49,
  "scanned": "2026-12-15T08:00:00+00:00",
  "next_attempt_time": "2026-12-15T10:00:00+00:00",
  "client": "Bitcoin Core",
  "version": "30.0.0",
  "first_seen": "2026-11-01T12:00:00+00:00",
  "last_seen": "2026-12-15T09:00:00+00:00",
  "uptime": {
    "uptime_24h": 99.5,
    "uptime_7d": 98.2,
    "uptime_30d": 97.9,
    "checks_30d": 720,
    "daily": [
      { "day": "2026-12-14", "ok": 23, "fail": 1 }
    ]
  },
  "cluster": { "prefix": "203.0.113.0/24", "nodes": 42 },
  "hosting": true
}
```

Notes: `cluster` is `null` when the node does not belong to any cached cluster. `uptime_24h/7d/30d` are percentages (`null` if there are no checks in the window). `hosting` indicates a datacenter/hosting ASN.

Errors: `404 {"error": "not found"}` when the address is unknown; `500 {"error": "internal error"}` on database failure.

---

## `GET /api/v2/history`

Time series of one network metric built from network snapshots (hourly), downsampled to at most 200 points.

Query parameters:

| Parameter | Required | Description |
|---|---|---|
| `metric` | yes | Metric to plot (see list below). |
| `range` | no | `24h`, `7d`, `30d`, `90d`, `1y`, `all`. Default `7d`; unknown values fall back to `7d`. |
| `share` | no | If `true`, values are expressed as a percentage of reachable nodes (one decimal). Default `false`. |

Valid `metric` values:

- Simple: `reachable`, `total_known`, `archive`, `pruned`, `synced`, `tip_height`
- `network:<network>` with `<network>` in `ipv4`, `ipv6`, `onion`, `i2p`, `cjdns`, `yggdrasil`
- `service:<service>` with `<service>` in `p2p_v2`, `compact_filters`, `witness`, `bloom`, `network_limited`
- `client:<name>`, `country:<ISO code>`, `asn:<number>` (any non-empty dynamic key present in snapshots)

```json
{
  "metric": "service:p2p_v2",
  "range": "7d",
  "points": [
    { "t": "2026-12-08T10:00:00+00:00", "v": 210.0 },
    { "t": "2026-12-15T10:00:00+00:00", "v": 300.0 }
  ]
}
```

`t` is an RFC 3339 timestamp; `v` is `null` when the metric is absent from that snapshot (e.g. backfilled rows).

Errors: `400 {"error": "unknown metric"}` when `metric` is missing or invalid.

---

## `GET /api/v2/export/nodes.csv`

Full CSV dump of all reachable (incoming) nodes. Served as an attachment; the generated body is cached for 10 minutes. No parameters.

Columns (header row included):

```
address,port,network,client,version,protocol_version,services,start_height,country,asn,isp,first_seen,last_seen
```

Example body:

```csv
address,port,network,client,version,protocol_version,services,start_height,country,asn,isp,first_seen,last_seen
203.0.113.5,8333,ipv4,Bitcoin Core,30.0.0,70016,NETWORK|WITNESS,869950,US,16509,Amazon,2026-11-01T12:00:00+00:00,2026-12-15T09:00:00+00:00
```

`services` is a `|`-separated list of service flags; empty values appear as empty fields. On database failure a header-only CSV is returned.

---

## `GET /api/v2/export/snapshots.json`

Hourly network snapshots as a JSON array. `24h`, `7d` and `30d` return every snapshot; `90d` returns one every 6 hours and `1y` one per day. Responses are cached for 10 minutes.

Query parameters:

| Parameter | Required | Description |
|---|---|---|
| `range` | no | `24h`, `7d`, `30d`, `90d`, `1y`. Default `30d`; unknown values fall back to `30d`. |

```json
[
  {
    "t": "2026-12-15T09:00:00+00:00",
    "data": {
      "reachable": 12345,
      "total_known": 50000,
      "archive": 10000,
      "pruned": 1500,
      "networks": { "ipv4": 11000, "ipv6": 500, "onion": 300, "i2p": 100, "cjdns": 0, "yggdrasil": 50 },
      "clients": { "Bitcoin Core": 10000 },
      "countries": { "US": 3000 },
      "asns": { "16509": 1200 },
      "services": { "p2p_v2": 300, "witness": 9000, "compact_filters": 200, "bloom": 50, "network_limited": 1600 }
    }
  }
]
```

On database failure an empty array `[]` is returned.

---

## `GET /api/v2/check`

Live reachability check of your node (P2P `version` handshake probe). Does not touch the database: the server connects to the given address and reports the handshake it received.

Query parameters:

| Parameter | Required | Description |
|---|---|---|
| `address` | yes | Public IPv4/IPv6 address, `.onion` (v2/v3) or `.b32.i2p` hostname. Private/loopback ranges are rejected (SSRF protection). |
| `port` | no | TCP port, `1`–`65535`. Default `8333`. |

```json
{
  "address": "203.0.113.5",
  "port": 8333,
  "reachable": true,
  "latency_ms": 142,
  "user_agent": "/Satoshi:30.0.0/",
  "protocol_version": 70016,
  "services": ["network", "witness"],
  "start_height": 869950,
  "error": null,
  "checked_at": "2026-12-15T10:00:00+00:00"
}
```

When unreachable, `reachable` is `false`, `latency_ms` is `null` and `error` explains why (e.g. `"connection refused"`, `"connection timed out"`). Probe timeouts: 10 s clearnet, 30 s via Tor/I2P.

Limits: 20 checks per hour per client IP; at most 8 concurrent probes.

Errors:

- `400 {"error": "invalid address"}` — missing/empty/malformed address or invalid port.
- `429 {"error": "rate limit exceeded"}` — hourly per-IP limit reached.
- `429 {"error": "busy, retry"}` — all probe slots busy; retry later.

---

## `GET /api/v2/nonlistening`

Estimate of the nodes that don't accept incoming connections, derived from the peers that connect to the server's listener.

No parameters. The window is the last complete UTC day (`window_end` is its closing midnight UTC); `history` covers that day plus the 6 previous days, oldest first.

Fields:

- `seen_clearnet`: non-listening IPv4/IPv6 peers seen in the window (`reachable = false`, not crawlers). One `(peer_hash, soft, start_height / 144)` band = one node, so several nodes behind one NAT count separately.
- `seen_unknown`: same, but the connect-back check is still pending.
- `seen_reachable`: distinct listening IPv4/IPv6 peers that connected in the window (calibration sample).
- `crawlers`: distinct peers flagged as crawlers. `tor_i2p_connections`: connections arriving over loopback (Tor/I2P), counted, not hashed.
- `reachable_nodes` (all networks, as in `/api/v2/summary`) and `reachable_clearnet` (IPv4/IPv6).
- `estimate`: `null` while `seen_reachable < 30`. Otherwise `mid = seen_clearnet × reachable_clearnet / seen_reachable` (listening and non-listening nodes connect out at the same rate, so the share of listening nodes that reached the server gives the per-node daily probability). `low`/`high` = min/max of the daily estimates over the 7 days × 0.8/1.25, never below `seen_clearnet`.
- `history[]`: `{day, seen_clearnet, seen_reachable}`.
- `method`: plain-English explanation shown in the app.

Inbound peer IPs are stored for 90 days for internal use only; the API publishes aggregates (and, for `/api/v2/node/{address}`, the last contact of that one address).

---

## `GET /api/v2/events/stats`

Counts of the availability and version-change events recorded per address (`address_events`), used to estimate unique nodes: the addresses of one node go down/up and change version at the same moments. Computed on demand; no parameters.

Event kinds:

- `down`: a previously reachable address failed two consecutive times (one-off blips are ignored). Its `detail` is the time of the first failed attempt, in ISO format (retries are 4-24 h apart, so the outage started between the last success and that time).
- `up`: an address with two or more consecutive failures answered again. Its `detail` is the number of seconds it was down (time since the matching `down` event), or `null`.
- `soft`: the stored user agent of an address changed. Its `detail` is `"old -> new"`.

```json
{
  "last_24h": { "down": 120, "up": 98, "soft": 7 },
  "total": 45231
}
```

`last_24h` counts events of the previous 24 hours by kind; `total` is all events currently stored (retention: 90 days). When there is no data yet, the endpoint returns zeros.

---

## `GET /api/v2/blocks`

Latest blocks with statistics from Crawly's own pruned Bitcoin Core node and, when available, how fast each block spread among the nodes Crawly watches. Parameter `limit` (default 20, 1..100). Newest first; `[]` when there is no data. Cached 60 s.

```json
[{
  "height": 980828, "hash": "0000…", "time": "2026-12-19T18:31:02Z",
  "size": 1650000, "weight": 3993000, "tx_count": 4120,
  "total_fee_sat": 2140000, "subsidy_sat": 312500000,
  "feerate": { "min": 1, "p10": 1, "p50": 2, "p90": 6, "max": 250 },
  "miner": "Foundry USA", "interval_s": 512,
  "propagation": { "peers": 112, "first_seen": "2026-12-19T18:31:09.412Z", "p50_ms": 620, "p90_ms": 3900 }
}]
```

- `feerate`: sat/vB percentiles of the block's transactions (integers; low-fee blocks often have `p50` = 0 or 1). `miner` comes from the coinbase tag (`null` if unknown).
- `interval_s`: seconds since the previous block's timestamp (`null` if unknown; miners' clocks are approximate, it can even be negative).
- `propagation`: `null` unless at least 10 watched nodes announced the block. For each announcement, delay = its time minus the first time any watched node announced that block (from either vantage point). `p50_ms`/`p90_ms` are percentiles of those delays: half / 90 % of the watched nodes had announced the block that many milliseconds after the first one. `peers` = announcements counted.

---

## `GET /api/v2/propagation`

Block propagation summary over the last `days` (1, 7 or 30; other values are rounded to one of these; default 7), for blocks first seen in that window with at least 10 announcements. Cached 60 s.

```json
{
  "days": 7, "blocks": 980, "p50_ms": 601, "p90_ms": 4288,
  "by_network": [{ "network": "ipv4", "announcements": 98000, "p50_ms": 437, "p90_ms": 2359 }],
  "by_software": [{ "software": "Bitcoin Core", "announcements": 150000, "p50_ms": 582, "p90_ms": 3378 }],
  "by_vantage": [{ "vantage": "main", "announcements": 140000, "p50_ms": 573, "p90_ms": 3143 }],
  "daily": [{ "day": "2026-12-19", "blocks": 140, "p50_ms": 584, "p90_ms": 3763 }]
}
```

- `network`: `ipv4`, `ipv6` or `onionv3` (Tor adds its own latency). `software`: `Bitcoin Core`, `Bitcoin Knots` or `Other`. `vantage`: Crawly's measuring server (`main` in Toronto with Tor; `crawlyback`, a second server, without Tor).
- `daily`: per UTC day, the average of the blocks' own p50/p90. Sorted by day.
- How it is measured: each server keeps long-lived connections to ~100 / ~40 listening nodes and records when each one announces a new block (`inv` or `headers`). Only announcements are recorded; Crawly never downloads blocks. When there is no data, counts are 0, percentiles `null` and lists empty.

---

## Donations

Bitcoin on-chain donations for the website. The server holds only the account's extended **public** key (`CRAWLY_DONATE_XPUB`, xpub or zpub; private keys are rejected), so it can derive addresses but never spend. The key never leaves the server and is never logged. Without a valid key both endpoints answer `404 {"error":"donations not configured"}`.

Addresses are native SegWit (`0/i` of the account) and rotate: as soon as the current address receives any payment (checked every 2 minutes over Tor), the next one is served. No totals are published.

### `GET /api/v2/donate`

`200 {"address":"bc1q…","uri":"bitcoin:bc1q…","qr":"/api/v2/donate/qr.svg"}`. `Cache-Control: no-store`.

### `GET /api/v2/donate/qr.svg`

QR code (`image/svg+xml`, about 300 px, error correction M) of the current address as an uppercase BIP21 URI (`BITCOIN:BC1Q…`). `Cache-Control: no-store`.

Errors: `500 {"error":"donation address unavailable"}`.

---

## Listener mode

Crawly can run as a passive listener only: it accepts incoming P2P connections, records them in `inbound_peers`, and optionally announces itself to random incoming nodes. No migrations, crawler, stats cache, maintenance jobs or public API are started. The only endpoint served is `GET /health`, bound to loopback (`127.0.0.1:3000`).

Environment variables:

- `CRAWLY_MODE=listener`: enables listener mode (case-insensitive, trimmed). Any other value runs the normal crawler + API mode.
- `CRAWLY_VANTAGE`: point-of-reference name recorded in `inbound_peers.vantage` (default `main`).
- `CRAWLY_ANNOUNCE`: comma-separated public `ip:port` addresses announced to the network in an `addr` message. Unset or empty: no announcement. At most 120 announcements per hour.

Required database permissions:

- `SELECT` on `bnetwork` (`address`, `port`, `type`, `incoming`): to pick a random incoming IPv4/IPv6 node to announce to.
- `SELECT`, `INSERT`, `UPDATE` on `inbound_peers`: to record the inbound peers that connect to the listener.
