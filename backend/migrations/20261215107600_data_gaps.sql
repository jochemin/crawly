-- Huecos en los datos causados por Crawly (no por la red): mientras dura un
-- hueco, las series afectadas se devuelven como null en /api/v2/history.
-- network: 'onion' | 'i2p' | 'clearnet'. ended_at NULL = hueco abierto.
CREATE TABLE IF NOT EXISTS data_gaps (
    id BIGSERIAL PRIMARY KEY,
    network TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL,
    ended_at TIMESTAMPTZ,
    reason TEXT
);
CREATE INDEX IF NOT EXISTS idx_data_gaps_started ON data_gaps (started_at);

-- Cortes de Tor en el servidor de producción, localizados en network_snapshots.
INSERT INTO data_gaps (network, started_at, ended_at, reason)
SELECT 'onion', '2026-10-28 20:00+00', '2026-11-05 12:00+00', 'Crawly could not reach Tor (server-side outage)'
WHERE NOT EXISTS (SELECT 1 FROM data_gaps WHERE started_at = '2026-10-28 20:00+00');
INSERT INTO data_gaps (network, started_at, ended_at, reason)
SELECT 'onion', '2026-11-12 18:00+00', '2026-11-14 22:00+00', 'Crawly had trouble reaching Tor (server-side outage)'
WHERE NOT EXISTS (SELECT 1 FROM data_gaps WHERE started_at = '2026-11-12 18:00+00');
