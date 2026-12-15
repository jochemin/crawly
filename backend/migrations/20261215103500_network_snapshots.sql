CREATE TABLE IF NOT EXISTS network_snapshots (
    snapshot_time TIMESTAMPTZ PRIMARY KEY,
    data JSONB NOT NULL
);

-- Backfill desde hourly_stats: los snapshots previos solo tienen los conteos
-- básicos que guardaba la instantánea horaria antigua.
INSERT INTO network_snapshots
SELECT snapshot_time, jsonb_build_object(
    'reachable', incoming_nodes,
    'total_known', total_nodes,
    'networks', jsonb_build_object(
        'ipv4', ipv4_nodes,
        'ipv6', ipv6_nodes,
        'onion', onion_nodes
    ),
    'archive', archive_nodes,
    'backfilled', true
)
FROM hourly_stats
ON CONFLICT DO NOTHING;