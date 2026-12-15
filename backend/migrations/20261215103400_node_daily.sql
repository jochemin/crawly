CREATE TABLE IF NOT EXISTS node_daily (
    address TEXT NOT NULL,
    day DATE NOT NULL,
    ok INTEGER NOT NULL DEFAULT 0,
    fail INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (address, day)
);

CREATE INDEX IF NOT EXISTS idx_node_daily_day ON node_daily (day);