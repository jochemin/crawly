CREATE TABLE IF NOT EXISTS inbound_peers (
    day DATE NOT NULL,
    peer_hash TEXT NOT NULL,
    net TEXT NOT NULL, -- ipv4 | ipv6 | tor | i2p | local
    soft TEXT,
    services TEXT,
    start_height INT,
    relay BOOL,
    connections INT DEFAULT 1,
    first_seen TIMESTAMPTZ,
    last_seen TIMESTAMPTZ,
    reachable BOOL NULL,
    crawler BOOL DEFAULT FALSE,
    sent_getaddr BOOL DEFAULT FALSE,
    sent_inv BOOL DEFAULT FALSE,
    duration_s INT,
    PRIMARY KEY (day, peer_hash, soft, start_height)
);

CREATE INDEX IF NOT EXISTS idx_inbound_peers_day ON inbound_peers (day);