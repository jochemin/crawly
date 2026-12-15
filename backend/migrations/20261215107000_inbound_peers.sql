-- Conexiones entrantes (2.1): para estimar los nodos que no escuchan y para
-- decir a quien consulte su dirección cuándo se conectó por última vez.
-- La IP se guarda en claro (uso interno; la API solo publica agregados y la
-- consulta de una dirección concreta). Retención: 90 días.
CREATE TABLE IF NOT EXISTS inbound_peers (
    day DATE NOT NULL,
    ip TEXT NOT NULL,
    net TEXT NOT NULL, -- ipv4 | ipv6 | local (Tor/I2P por loopback)
    soft TEXT NOT NULL DEFAULT '',
    services TEXT,
    start_height INT NOT NULL DEFAULT 0,
    relay BOOL,
    connections INT DEFAULT 1,
    first_seen TIMESTAMPTZ,
    last_seen TIMESTAMPTZ,
    reachable BOOL NULL,
    crawler BOOL DEFAULT FALSE,
    sent_getaddr BOOL DEFAULT FALSE,
    sent_inv BOOL DEFAULT FALSE,
    duration_s INT,
    PRIMARY KEY (day, ip, soft, start_height)
);

CREATE INDEX IF NOT EXISTS idx_inbound_peers_day ON inbound_peers (day);
CREATE INDEX IF NOT EXISTS idx_inbound_peers_ip ON inbound_peers (ip, last_seen DESC);
