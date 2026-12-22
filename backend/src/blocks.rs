//! API pública de bloques y propagación (/api/v2/blocks y /api/v2/propagation).
//! Las consultas devuelven el JSON ya armado por PostgreSQL (como texto) y se
//! guardan 60 s en memoria por parámetro. Ante un error de BD se responde 200
//! con valores vacíos y se registra el fallo.

use crate::db::Database;
use axum::extract::Query;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(60);
/// Un bloque solo cuenta para la propagación con al menos 10 anuncios.
const MIN_ANNOUNCEMENTS: i64 = 10;

fn cache() -> &'static Mutex<HashMap<String, (Instant, Value)>> {
    static C: OnceLock<Mutex<HashMap<String, (Instant, Value)>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached(key: &str) -> Option<Value> {
    let c = cache().lock().unwrap();
    c.get(key).filter(|(t, _)| t.elapsed() < CACHE_TTL).map(|(_, v)| v.clone())
}

fn store(key: String, v: &Value) {
    let mut c = cache().lock().unwrap();
    c.retain(|_, (t, _)| t.elapsed() < CACHE_TTL);
    c.insert(key, (Instant::now(), v.clone()));
}

fn clamp(v: Option<i64>, default: i64, min: i64, max: i64) -> i64 {
    v.unwrap_or(default).clamp(min, max)
}

fn snap_days(d: i64) -> i64 {
    match d {
        ..=1 => 1,
        2..=7 => 7,
        _ => 30,
    }
}

#[derive(Deserialize)]
pub struct BlocksParams {
    limit: Option<i64>,
}

#[derive(Deserialize)]
pub struct PropagationParams {
    days: Option<i64>,
}

// Retraso de cada anuncio respecto al primero visto de ese bloque (ms).
const DELAYS_CTE: &str = r#"
    d AS (
        SELECT block_hash, vantage, network, software, announced_at,
               MIN(announced_at) OVER (PARTITION BY block_hash) AS first_seen,
               COUNT(*) OVER (PARTITION BY block_hash) AS n
        FROM block_announcements
        WHERE {FILTER}
    ),
    dd AS (
        SELECT *, EXTRACT(EPOCH FROM (announced_at - first_seen)) * 1000 AS ms
        FROM d WHERE n >= $2
    )
"#;

const BLOCKS_SQL: &str = r#"
    WITH b AS (SELECT * FROM block_stats ORDER BY height DESC LIMIT $1),
    {DELAYS},
    p AS (
        SELECT block_hash, COUNT(*) AS peers, MIN(first_seen) AS first_seen,
               percentile_cont(0.5) WITHIN GROUP (ORDER BY ms) AS p50,
               percentile_cont(0.9) WITHIN GROUP (ORDER BY ms) AS p90
        FROM dd GROUP BY block_hash
    )
    SELECT COALESCE(json_agg(json_build_object(
        'height', b.height,
        'hash', b.hash,
        'time', to_char(b.block_time AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
        'size', b.size,
        'weight', b.weight,
        'tx_count', b.tx_count,
        'total_fee_sat', b.total_fee_sat,
        'subsidy_sat', b.subsidy_sat,
        'feerate', json_build_object('min', b.feerate_min, 'p10', b.feerate_p10,
                   'p50', b.feerate_p50, 'p90', b.feerate_p90, 'max', b.feerate_max),
        'miner', b.miner,
        'interval_s', EXTRACT(EPOCH FROM (b.block_time - prev.block_time))::bigint,
        'propagation', CASE WHEN p.block_hash IS NULL THEN NULL ELSE json_build_object(
            'peers', p.peers,
            'first_seen', to_char(p.first_seen AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
            'p50_ms', round(p.p50::numeric), 'p90_ms', round(p.p90::numeric)) END
    ) ORDER BY b.height DESC), '[]'::json)::text
    FROM b
    LEFT JOIN block_stats prev ON prev.height = b.height - 1
    LEFT JOIN p ON p.block_hash = b.hash
"#;

const PROPAGATION_SQL: &str = r#"
    WITH w AS (
        SELECT block_hash FROM block_announcements
        GROUP BY block_hash
        HAVING MIN(announced_at) >= NOW() - make_interval(days => $1::int)
    ),
    {DELAYS},
    g AS (
        SELECT *, CASE
            WHEN software ILIKE '%knots%' THEN 'Bitcoin Knots'
            WHEN software LIKE '/Satoshi:%' THEN 'Bitcoin Core'
            ELSE 'Other' END AS client
        FROM dd
    ),
    per_block AS (
        SELECT block_hash, MIN(first_seen) AS first_seen,
               percentile_cont(0.5) WITHIN GROUP (ORDER BY ms) AS p50,
               percentile_cont(0.9) WITHIN GROUP (ORDER BY ms) AS p90
        FROM g GROUP BY block_hash
    )
    SELECT json_build_object(
        'days', $1::int,
        'blocks', (SELECT COUNT(*) FROM per_block),
        'p50_ms', (SELECT round((percentile_cont(0.5) WITHIN GROUP (ORDER BY ms))::numeric) FROM g),
        'p90_ms', (SELECT round((percentile_cont(0.9) WITHIN GROUP (ORDER BY ms))::numeric) FROM g),
        'by_network', COALESCE((SELECT json_agg(x ORDER BY x.announcements DESC) FROM (
            SELECT network, COUNT(*) AS announcements,
                   round((percentile_cont(0.5) WITHIN GROUP (ORDER BY ms))::numeric) AS p50_ms,
                   round((percentile_cont(0.9) WITHIN GROUP (ORDER BY ms))::numeric) AS p90_ms
            FROM g GROUP BY network) x), '[]'::json),
        'by_software', COALESCE((SELECT json_agg(x ORDER BY x.announcements DESC) FROM (
            SELECT client AS software, COUNT(*) AS announcements,
                   round((percentile_cont(0.5) WITHIN GROUP (ORDER BY ms))::numeric) AS p50_ms,
                   round((percentile_cont(0.9) WITHIN GROUP (ORDER BY ms))::numeric) AS p90_ms
            FROM g GROUP BY client) x), '[]'::json),
        'by_vantage', COALESCE((SELECT json_agg(x ORDER BY x.announcements DESC) FROM (
            SELECT vantage, COUNT(*) AS announcements,
                   round((percentile_cont(0.5) WITHIN GROUP (ORDER BY ms))::numeric) AS p50_ms,
                   round((percentile_cont(0.9) WITHIN GROUP (ORDER BY ms))::numeric) AS p90_ms
            FROM g GROUP BY vantage) x), '[]'::json),
        'daily', COALESCE((SELECT json_agg(x ORDER BY x.day) FROM (
            SELECT to_char(first_seen AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS day, COUNT(*) AS blocks,
                   round(avg(p50)::numeric) AS p50_ms, round(avg(p90)::numeric) AS p90_ms
            FROM per_block GROUP BY 1) x), '[]'::json)
    )::text
"#;

fn blocks_sql() -> String {
    BLOCKS_SQL.replace(
        "{DELAYS}",
        &DELAYS_CTE.replace("{FILTER}", "block_hash IN (SELECT hash FROM b)"),
    )
}

fn propagation_sql() -> String {
    PROPAGATION_SQL.replace(
        "{DELAYS}",
        &DELAYS_CTE.replace("{FILTER}", "block_hash IN (SELECT block_hash FROM w)"),
    )
}

async fn query_json(db: &Database, sql: &str, p1: i64) -> anyhow::Result<Value> {
    let text: String = sqlx::query_scalar(sql)
        .bind(p1)
        .bind(MIN_ANNOUNCEMENTS)
        .fetch_one(&db.0)
        .await?;
    Ok(serde_json::from_str(&text)?)
}

/// GET /api/v2/blocks?limit=N (20 por defecto, 1..100): los últimos bloques.
pub async fn blocks_api(
    Query(params): Query<BlocksParams>,
    axum::Extension(db): axum::Extension<Arc<Database>>,
) -> Json<Value> {
    let limit = clamp(params.limit, 20, 1, 100);
    let key = format!("blocks:{}", limit);
    if let Some(v) = cached(&key) {
        return Json(v);
    }
    match query_json(&db, &blocks_sql(), limit).await {
        Ok(v) => {
            store(key, &v);
            Json(v)
        }
        Err(e) => {
            tracing::error!("Fallo al obtener los bloques: {:#}", e);
            Json(json!([]))
        }
    }
}

/// GET /api/v2/propagation?days=N (7 por defecto; se redondea a 1, 7 o 30).
pub async fn propagation_api(
    Query(params): Query<PropagationParams>,
    axum::Extension(db): axum::Extension<Arc<Database>>,
) -> Json<Value> {
    // Solo 1, 7 o 30 días: limita las variantes caras en caché.
    let days = snap_days(clamp(params.days, 7, 1, 30));
    let key = format!("propagation:{}", days);
    if let Some(v) = cached(&key) {
        return Json(v);
    }
    match query_json(&db, &propagation_sql(), days).await {
        Ok(v) => {
            store(key, &v);
            Json(v)
        }
        Err(e) => {
            tracing::error!("Fallo al calcular la propagación: {:#}", e);
            Json(json!({
                "days": days, "blocks": 0, "p50_ms": null, "p90_ms": null,
                "by_network": [], "by_software": [], "by_vantage": [], "daily": []
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limites_de_parametros() {
        // None -> valor por defecto.
        assert_eq!(clamp(None, 20, 1, 100), 20);
        // Por debajo del mínimo -> mínimo.
        assert_eq!(clamp(Some(0), 20, 1, 100), 1);
        assert_eq!(clamp(Some(-3), 7, 1, 30), 1);
        // Por encima del máximo -> máximo.
        assert_eq!(clamp(Some(500), 20, 1, 100), 100);
        // Dentro del rango -> sin cambios.
        assert_eq!(clamp(Some(50), 20, 1, 100), 50);
    }

    #[test]
    fn periodos_de_propagacion() {
        // Se redondea a 1, 7 o 30.
        assert_eq!(snap_days(0), 1);
        assert_eq!(snap_days(1), 1);
        assert_eq!(snap_days(2), 7);
        assert_eq!(snap_days(3), 7);
        assert_eq!(snap_days(5), 7);
        assert_eq!(snap_days(7), 7);
        assert_eq!(snap_days(8), 30);
        assert_eq!(snap_days(10), 30);
        assert_eq!(snap_days(20), 30);
        assert_eq!(snap_days(30), 30);
        assert_eq!(snap_days(365), 30);
    }

    #[test]
    fn sql_sin_marcadores() {
        let blocks = blocks_sql();
        assert!(!blocks.is_empty());
        assert!(!blocks.contains('{'));
        assert!(!blocks.contains("{FILTER}"));
        let propagation = propagation_sql();
        assert!(!propagation.is_empty());
        assert!(!propagation.contains("{DELAYS}"));
        assert!(!propagation.contains("{FILTER}"));
    }
}
