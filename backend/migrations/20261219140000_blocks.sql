-- Anuncios de bloques: cuándo cada peer observado anunció cada bloque,
-- desde cada punto de vista (vantage) de Crawly.
CREATE TABLE IF NOT EXISTS block_announcements (
    block_hash TEXT NOT NULL,
    vantage TEXT NOT NULL,
    peer TEXT NOT NULL,
    network TEXT NOT NULL, -- 'ipv4' | 'ipv6' | 'onionv3'
    software TEXT, -- user agent sin procesar; puede ser NULL
    announced_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (block_hash, vantage, peer)
);

CREATE INDEX IF NOT EXISTS idx_block_announcements_announced_at ON block_announcements (announced_at);
CREATE INDEX IF NOT EXISTS idx_block_announcements_block_hash ON block_announcements (block_hash);

-- Estadísticas por altura de bloque, escritas desde el propio nodo Bitcoin
-- Core podado de Crawly; nunca desde el rastreador (crawler). Las tarifas
-- están en sat/vB.
CREATE TABLE IF NOT EXISTS block_stats (
    height INTEGER PRIMARY KEY,
    hash TEXT NOT NULL UNIQUE,
    block_time TIMESTAMPTZ NOT NULL,
    size INTEGER NOT NULL,
    weight INTEGER NOT NULL,
    tx_count INTEGER NOT NULL,
    total_fee_sat BIGINT NOT NULL,
    subsidy_sat BIGINT NOT NULL,
    feerate_min REAL,
    feerate_p10 REAL,
    feerate_p50 REAL,
    feerate_p90 REAL,
    feerate_max REAL, -- todas en sat/vB
    miner TEXT,
    coinbase_tag TEXT,
    inserted_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_block_stats_block_time ON block_stats (block_time);