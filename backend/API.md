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

Raw network snapshots (no downsampling) as a JSON array.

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

Estimate of the non-listening node population (nodes behind NAT that only make outbound connections), derived from the inbound peers observed by the server's passive listener.

No parameters. The window is the last complete UTC day: `window_end` is its closing midnight UTC, and `history` covers that day plus the 6 previous days (oldest first) for a sparkline.

```json
{
  "window_end": "2026-12-15T00:00:00+00:00",
  "seen_clearnet": 4210,
  "seen_unknown": 310,
  "crawlers": 55,
  "tor_i2p_connections": 128,
  "reachable_nodes": 12345,
  "estimate": { "low": 4210, "mid": 2078898, "high": 5197245 },
  "history": [
    { "day": "2026-12-08", "seen_clearnet": 3980 },
    { "day": "2026-12-09", "seen_clearnet": 4012 },
    { "day": "2026-12-10", "seen_clearnet": 4155 },
    { "day": "2026-12-11", "seen_clearnet": 4102 },
    { "day": "2026-12-12", "seen_clearnet": 4301 },
    { "day": "2026-12-13", "seen_clearnet": 4188 },
    { "day": "2026-12-14", "seen_clearnet": 4210 }
  ],
  "method": "Counts the non-listening peers seen in the last complete 24 h (same IP, software and height band = one node behind a NAT) and scales them by the reachable nodes currently known, assuming each one contacts about 10 reachable peers per day (high) or 25 (mid). Rough estimate: capture-recapture with a second listening node would be more accurate."
}
```

Field notes:

- `seen_clearnet`: distinct peers in the window with `reachable = false`, `crawler = false` and IPv4/IPv6 net. A `(peer_hash, soft, start_height rounded down to a multiple of 144 blocks)` triple counts as one node: the same IP with different software or height is a different node behind one NAT.
- `seen_unknown`: same criteria but reachability still pending (`reachable IS NULL`).
- `crawlers`: distinct `peer_hash` values flagged as crawler in the window.
- `tor_i2p_connections`: total connection count of `local` peers (loopback, i.e. Tor/I2P hidden-service relays).
- `reachable_nodes`: current reachable listening nodes (the same number as `reachable` in `/api/v2/summary`).
- `estimate`: `low` is the observed count; `high` = round(seen_clearnet × reachable_nodes / 10); `mid` = round(seen_clearnet × reachable_nodes / 25), clamped to `[low, high]`. The 10/25 divisor is the assumed average number of distinct reachable peers a non-listening node contacts per day (10 outbound slots + feelers); it is uncertain and will be replaced by capture-recapture with a second listening node.
- `method`: short plain-English explanation of the method.

When there is no data yet (fresh `inbound_peers`), the endpoint returns zeros and a seven-day history of zeros.

---

## `GET /api/v2/events/stats`

Counts of the availability and version-change events recorded per address (`address_events`), used to estimate unique nodes: the addresses of one node go down/up and change version at the same moments. Computed on demand; no parameters.

Event kinds:

- `down`: a previously reachable address failed two consecutive times (one-off blips are ignored). Its `detail` is the time of its last known success, in ISO format.
- `up`: an address with two or more consecutive failures answered again. Its `detail` is the number of seconds it was down (time since the matching `down` event), or `null`.
- `soft`: the stored user agent of an address changed. Its `detail` is `"old -> new"`.

```json
{
  "last_24h": { "down": 120, "up": 98, "soft": 7 },
  "total": 45231
}
```

`last_24h` counts events of the previous 24 hours by kind; `total` is all events currently stored (retention: 90 days). When there is no data yet, the endpoint returns zeros.
