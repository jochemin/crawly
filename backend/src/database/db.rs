use anyhow::{Context, Result};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::Row;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

#[derive(Serialize)]
pub struct NodeInfo {
    pub address: String,
    pub soft: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub isp: Option<String>,
    pub detected: Option<chrono::DateTime<chrono::Utc>>,
    pub added: Option<chrono::DateTime<chrono::Utc>>,
    pub incoming: Option<bool>,
}

#[derive(Serialize, Debug)]
pub struct NodeDetail {
    pub address: String,
    pub soft: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub isp: Option<String>,
    pub detected: Option<chrono::DateTime<chrono::Utc>>,
    pub added: Option<chrono::DateTime<chrono::Utc>>,
    pub incoming: Option<bool>,
    #[serde(rename = "network")]
    pub node_type: Option<String>,
    pub port: Option<i32>,
    pub services: Vec<String>,
    pub protocol_version: Option<i32>,
    pub start_height: Option<i32>,
    pub relay: Option<bool>,
    pub reliability_score: Option<i32>,
    pub consecutive_failures: Option<i32>,
    pub asn: Option<String>,
    pub region: Option<String>,
    pub latitude: Option<f32>,
    pub longitude: Option<f32>,
    pub scanned: Option<chrono::DateTime<chrono::Utc>>,
    pub next_attempt_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// Convierte el texto "ServiceFlags(A|B|C)" de la columna `services` en una
/// lista de nombres de flags. Devuelve una lista vacía si el valor es nulo,
/// "ServiceFlags(NONE)" o no tiene el formato esperado.
fn parse_service_flags(services: Option<&str>) -> Vec<String> {
    let inner = services
        .and_then(|s| s.strip_prefix("ServiceFlags("))
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or("");
    if inner.is_empty() || inner == "NONE" {
        return Vec::new();
    }
    inner
        .split('|')
        .filter(|flag| !flag.is_empty())
        .map(|flag| flag.to_string())
        .collect()
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct ClientCount {
    #[sqlx(default)]
    pub client: Option<String>,
    pub count: i64,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug, Clone)]
pub struct SoftwareCount {
    pub soft: Option<String>,
    pub node_count: i64,
}

#[derive(Serialize, Debug)]
pub struct ProtocolStats {
    pub protocol: String,
    pub total_nodes: i64,
    pub top_clients: Vec<ClientCount>,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct HourlyStat {
    pub snapshot_time: chrono::DateTime<chrono::Utc>,
    pub total_nodes: Option<i64>,
    pub incoming_nodes: Option<i64>,
    pub archive_nodes: Option<i64>,
    pub ipv4_nodes: Option<i64>,
    pub ipv6_nodes: Option<i64>,
    pub onion_nodes: Option<i64>,
    pub top_software: Option<serde_json::Value>,
}

#[derive(Debug)]
pub struct DiscoveredNode {
    pub addr_type: String,
    pub addr_str: String,
    pub port: u16,
    pub services: String,
}

#[derive(Clone)]
pub struct Database(pub sqlx::PgPool);

pub enum NodeToScan {
    Ip(SocketAddr),
    Tor { address: String, port: u16 },
    I2p { address: String, port: u16 },
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct SoftwareVersionStat {
    #[sqlx(default)]
    pub soft: Option<String>,
    pub node_count: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct CombinedStats {
    pub total_nodes: i64,
    pub incoming_nodes: i64,
    pub archive_nodes: i64,
    pub ipv4_nodes: i64,
    pub ipv6_nodes: i64,
    pub tor_nodes: i64,
    pub i2p_nodes: i64,
    pub core30_nodes: i64,
    pub knots_nodes: i64,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct CountryRow {
    pub country: String,
    pub nodes: i64,
}

#[derive(Serialize, Debug)]
pub struct CountryEntry {
    pub country: String,
    pub nodes: i64,
    pub share: f64,
}

#[derive(Serialize, Debug)]
pub struct CountryStats {
    pub geolocated_nodes: i64,
    pub listening_nodes: i64,
    pub countries: Vec<CountryEntry>,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct ProviderRow {
    pub isp: String,
    pub asn: String,
    pub nodes: i64,
}

#[derive(Serialize, Debug)]
pub struct ProviderEntry {
    pub isp: String,
    pub asn: String,
    pub nodes: i64,
    pub share: f64,
}

#[derive(Serialize, Debug)]
pub struct ProviderStats {
    pub geolocated_nodes: i64,
    pub providers: Vec<ProviderEntry>,
    pub top5_share: f64,
    pub top10_share: f64,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct HealthRow {
    pub listening_nodes: i64,
    pub full_archive: i64,
    pub pruned: i64,
    pub witness: i64,
    pub compact_filters: i64,
    pub bloom: i64,
    pub p2p_v2: i64,
    pub tip_height: Option<i32>,
    pub synced: i64,
    pub behind_1_144: i64,
    pub behind_145_1008: i64,
    pub far_behind: i64,
    pub ahead_or_invalid: i64,
}

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct ProtocolVersionRow {
    pub version: i32,
    pub nodes: i64,
}

#[derive(Serialize, Debug)]
pub struct NodeUptimeDay {
    pub day: String,
    pub ok: i64,
    pub fail: i64,
}

#[derive(Serialize, Debug)]
pub struct NodeUptime {
    pub uptime_24h: Option<f64>,
    pub uptime_7d: Option<f64>,
    pub uptime_30d: Option<f64>,
    pub checks_30d: i64,
    pub daily: Vec<NodeUptimeDay>,
}

#[derive(sqlx::FromRow)]
struct NodeUptimeAggregates {
    ok_24h: i64,
    total_24h: i64,
    ok_7d: i64,
    total_7d: i64,
    ok_30d: i64,
    total_30d: i64,
}

#[derive(sqlx::FromRow)]
struct NodeUptimeDailyRow {
    day: String,
    ok: i64,
    fail: i64,
}

impl Database {
    pub async fn new() -> Result<Self> {
        dotenvy::dotenv().ok();
        let db_url =
            std::env::var("DATABASE_URL").context("DATABASE_URL no encontrada en el entorno")?;

        let pool = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(5))
            .connect(&db_url)
            .await
            .context("No se pudo crear el pool de conexiones a PostgreSQL")?;

        Ok(Database(pool))
    }

    pub async fn seed_nodes(&self) -> Result<()> {
        let initial_nodes = crate::common::first_nodes();

        for node in initial_nodes {
            let addr_type = if node.is_ipv4() { "ipv4" } else { "ipv6" };
            let address = node.ip().to_string();
            let port = node.port();

            self.upsert_addrv2_node(addr_type, &address, port, "")
                .await?;
        }
        Ok(())
    }

    pub async fn get_nodes_to_scan(&self, limit: u32) -> Result<Vec<NodeToScan>> {
        let records = sqlx::query!(
            r#"
            SELECT address, port, type as "node_type"
            FROM bnetwork 
            WHERE (next_attempt_time < NOW() OR next_attempt_time IS NULL)
            AND type IN ('ipv4', 'ipv6', 'onionv3', 'i2p')
            ORDER BY next_attempt_time ASC NULLS FIRST
            LIMIT $1
            "#,
            limit as i64
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener nodos para escanear")?;

        let nodes: Vec<NodeToScan> = records
            .into_iter()
            .filter_map(|row| {
                let addr = row.address.clone();
                let port = row.port.clone();
                let node_type = row.node_type.as_deref()?;

                match node_type {
                    "ipv4" | "ipv6" => {
                        if let (Ok(ip), Some(port_val)) = (addr.parse::<IpAddr>(), port) {
                            Some(NodeToScan::Ip(SocketAddr::new(ip, port_val as u16)))
                        } else {
                            tracing::warn!(
                                "No se pudo parsear la dirección IP o puerto: {} {}",
                                addr,
                                port.unwrap_or(-1)
                            );
                            None
                        }
                    }
                    "onionv2" | "onionv3" => {
                        if let Some(port_val) = port {
                            Some(NodeToScan::Tor {
                                address: addr,
                                port: port_val as u16,
                            })
                        } else {
                            tracing::warn!("Puerto faltante para nodo Tor: {}", addr);
                            None
                        }
                    }
                    "i2p" => {
                        if let Some(port_val) = port {
                            Some(NodeToScan::I2p {
                                address: addr,
                                port: port_val as u16,
                            })
                        } else {
                            tracing::warn!("Puerto faltante para nodo I2P: {}", addr);
                            None
                        }
                    }
                    _ => None,
                }
            })
            .collect();

        Ok(nodes)
    }

    pub async fn upsert_addrv2_node(
        &self,
        addr_type: &str,
        address: &str,
        port: u16,
        services: &str,
    ) -> Result<()> {
        let now = Utc::now();
        sqlx::query!(
            r#"
            INSERT INTO bnetwork (address, type, port, services, added, detected)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (address) DO UPDATE SET
            detected = $6
            "#,
            address,
            addr_type,
            port as i32,
            services,
            now,
            now
        )
        .execute(&self.0)
        .await
        .context(format!("Fallo en el upsert del nodo {}", address))?;

        Ok(())
    }

    pub async fn update_ip_info(
        &self,
        ip: &str,
        country: &str,
        city: &str,
        latitude: f32,
        longitude: f32,
        isp: &str,
        asn: &str,
    ) -> Result<()> {
        sqlx::query!(
            "UPDATE bnetwork SET country = $1, city = $2, latitude = $3, longitude = $4, isp = $5, asn = $6 WHERE address = $7",
            country,
            city,
            latitude,
            longitude,
            isp,
            asn,
            ip
        )
        .execute(&self.0)
        .await
        .context(format!("Fallo al actualizar los detalles de la ip {}", ip))?;

        Ok(())
    }

    pub async fn clean_db(&self) -> Result<()> {
        let result = sqlx::query!(
            r#"
        DELETE FROM bnetwork 
        WHERE 
            detected < NOW() - INTERVAL '2 days'
        "#
        )
        .execute(&self.0)
        .await
        .context("Error al limpiar la BBDD (clean_db)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de BBDD completada. Se eliminaron {} nodos antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    pub async fn clean_node_daily(&self) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM node_daily WHERE day < (now() AT TIME ZONE 'UTC')::date - 40",
        )
        .execute(&self.0)
        .await
        .context("Error al limpiar la BBDD (clean_node_daily)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de node_daily completada. Se eliminaron {} registros antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    pub async fn ip_info_list(&self) -> Result<Vec<String>> {
        let ips = sqlx::query_scalar!(
            "SELECT address FROM bnetwork WHERE type LIKE '%ipv%' AND country IS NULL LIMIT 2000"
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener la lista de IPs para enriquecer")?;

        Ok(ips)
    }

    pub async fn update_handshake_info(
        &self,
        address_with_port: &str,
        agent: &str,
        services: &str,
        protocol_version: i32,
        start_height: i32,
        relay: bool,
    ) -> Result<()> {
        let address = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let now = Utc::now();
        let address_str = address.to_string();
        let address_str = address_str.trim_matches(|c| c == '[' || c == ']');

        sqlx::query(
            r#"
            UPDATE bnetwork
            SET
                scanned = $1,
                soft = $2,
                services = $3,
                protocol_version = $4,
                start_height = $5,
                relay = $6
            WHERE address = $7
            "#,
        )
        .bind(now)
        .bind(agent)
        .bind(services)
        .bind(protocol_version)
        .bind(start_height)
        .bind(relay)
        .bind(address_str)
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al actualizar info del handshake para {}",
            address_str
        ))?;

        Ok(())
    }
    pub async fn get_total_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!("SELECT COUNT(*) FROM bnetwork")
            .fetch_one(&self.0)
            .await?
            .unwrap_or(0);
        Ok(count)
    }

    pub async fn get_combined_stats(&self) -> Result<CombinedStats> {
        let stats = sqlx::query_as!(
            CombinedStats,
            r#"
            SELECT
                COUNT(*) AS "total_nodes!",
                COUNT(*) FILTER (WHERE incoming = TRUE) AS "incoming_nodes!",
                COUNT(*) FILTER (WHERE services ~ '(NETWORK\||NETWORK\))' AND incoming = TRUE) AS "archive_nodes!",
                COUNT(*) FILTER (WHERE type = 'ipv4' AND incoming = TRUE) AS "ipv4_nodes!",
                COUNT(*) FILTER (WHERE type = 'ipv6' AND incoming = TRUE) AS "ipv6_nodes!",
                COUNT(*) FILTER (WHERE type IN ('onionv2', 'onionv3') AND incoming = TRUE) AS "tor_nodes!",
                COUNT(*) FILTER (WHERE type = 'i2p' AND incoming = TRUE) AS "i2p_nodes!",
                COUNT(*) FILTER (WHERE soft LIKE '/Satoshi:30%' AND incoming = TRUE) AS "core30_nodes!",
                COUNT(*) FILTER (WHERE soft LIKE '%Knots%' AND incoming = TRUE) AS "knots_nodes!"
            FROM bnetwork
            "#
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al obtener las estadísticas combinadas")?;

        Ok(stats)
    }

    pub async fn get_country_stats(&self) -> Result<CountryStats> {
        let geolocated_nodes: i64 = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
            AND country IS NOT NULL AND country <> ''"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);

        let listening_nodes: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM bnetwork WHERE incoming = TRUE")
            .fetch_one(&self.0)
            .await?
            .unwrap_or(0);

        let rows = sqlx::query_as!(
            CountryRow,
            r#"
            SELECT country as "country!", COUNT(*) as "nodes!"
            FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
            AND country IS NOT NULL AND country <> ''
            GROUP BY country
            ORDER BY COUNT(*) DESC
            "#
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener las estadísticas por país")?;

        let countries = rows
            .into_iter()
            .map(|r| CountryEntry {
                country: r.country,
                nodes: r.nodes,
                share: share_pct(r.nodes, geolocated_nodes),
            })
            .collect();

        Ok(CountryStats {
            geolocated_nodes,
            listening_nodes,
            countries,
        })
    }

    pub async fn get_provider_stats(&self) -> Result<ProviderStats> {
        let geolocated_nodes: i64 = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
            AND asn IS NOT NULL AND asn <> ''"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);

        let rows = sqlx::query_as!(
            ProviderRow,
            r#"
            WITH grouped AS (
                SELECT asn, COUNT(*) as nodes
                FROM bnetwork
                WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
                AND asn IS NOT NULL AND asn <> ''
                GROUP BY asn
            ),
            isp_ranked AS (
                SELECT asn, isp,
                    ROW_NUMBER() OVER (PARTITION BY asn ORDER BY COUNT(*) DESC, isp ASC) as rn
                FROM bnetwork
                WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
                AND asn IS NOT NULL AND asn <> ''
                GROUP BY asn, isp
            )
            SELECT COALESCE(m.isp, '') as "isp!", g.asn as "asn!", g.nodes as "nodes!"
            FROM grouped g
            JOIN isp_ranked m ON g.asn = m.asn AND m.rn = 1
            ORDER BY g.nodes DESC
            LIMIT 30
            "#
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener las estadísticas por proveedor")?;

        let providers: Vec<ProviderEntry> = rows
            .into_iter()
            .map(|r| ProviderEntry {
                isp: r.isp,
                asn: r.asn,
                nodes: r.nodes,
                share: share_pct(r.nodes, geolocated_nodes),
            })
            .collect();

        let top5_nodes: i64 = providers.iter().take(5).map(|p| p.nodes).sum();
        let top10_nodes: i64 = providers.iter().take(10).map(|p| p.nodes).sum();

        Ok(ProviderStats {
            geolocated_nodes,
            providers,
            top5_share: share_pct(top5_nodes, geolocated_nodes),
            top10_share: share_pct(top10_nodes, geolocated_nodes),
        })
    }

    pub async fn get_network_health_stats(&self) -> Result<serde_json::Value> {
        let row = sqlx::query_as!(
            HealthRow,
            r#"
            WITH tip AS (
                SELECT percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height) AS h
                FROM bnetwork
                WHERE incoming = TRUE AND start_height > 0
            )
            SELECT
                COUNT(*) AS "listening_nodes!",
                COUNT(*) FILTER (WHERE b.services ~ '(NETWORK\||NETWORK\))') AS "full_archive!",
                COUNT(*) FILTER (WHERE b.services ~ 'NETWORK_LIMITED\||NETWORK_LIMITED\)'
                                 AND b.services !~ '(NETWORK\||NETWORK\))') AS "pruned!",
                COUNT(*) FILTER (WHERE b.services ~ '(WITNESS\||WITNESS\))') AS "witness!",
                COUNT(*) FILTER (WHERE b.services ~ '(COMPACT_FILTERS\||COMPACT_FILTERS\))') AS "compact_filters!",
                COUNT(*) FILTER (WHERE b.services ~ '(BLOOM\||BLOOM\))') AS "bloom!",
                COUNT(*) FILTER (WHERE b.services ~ '(P2P_V2\||P2P_V2\))') AS "p2p_v2!",
                MAX(t.h) AS tip_height,
                COUNT(*) FILTER (WHERE t.h IS NOT NULL AND b.start_height > 0
                                 AND b.start_height BETWEEN t.h - 6 AND t.h + 6) AS "synced!",
                COUNT(*) FILTER (WHERE t.h IS NOT NULL AND b.start_height > 0
                                 AND b.start_height BETWEEN t.h - 144 AND t.h - 7) AS "behind_1_144!",
                COUNT(*) FILTER (WHERE t.h IS NOT NULL AND b.start_height > 0
                                 AND b.start_height BETWEEN t.h - 1008 AND t.h - 145) AS "behind_145_1008!",
                COUNT(*) FILTER (WHERE t.h IS NOT NULL AND b.start_height > 0
                                 AND b.start_height < t.h - 1008) AS "far_behind!",
                COUNT(*) FILTER (WHERE b.start_height IS NULL OR b.start_height <= 0
                                 OR (t.h IS NOT NULL AND b.start_height > t.h + 6)) AS "ahead_or_invalid!"
            FROM bnetwork b
            CROSS JOIN tip t
            WHERE b.incoming = TRUE
            "#
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al obtener las métricas de salud de la red")?;

        let version_rows = sqlx::query_as!(
            ProtocolVersionRow,
            r#"
            SELECT protocol_version AS "version!", COUNT(*) AS "nodes!"
            FROM bnetwork
            WHERE incoming = TRUE AND protocol_version IS NOT NULL
            GROUP BY protocol_version
            ORDER BY COUNT(*) DESC, protocol_version DESC
            LIMIT 8
            "#
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener las versiones de protocolo")?;

        Ok(serde_json::json!({
            "listening_nodes": row.listening_nodes,
            "services": {
                "full_archive": row.full_archive,
                "pruned": row.pruned,
                "witness": row.witness,
                "compact_filters": row.compact_filters,
                "bloom": row.bloom,
                "p2p_v2": row.p2p_v2
            },
            "v2_transport_share": share_pct(row.p2p_v2, row.listening_nodes),
            "tip_height": row.tip_height,
            "sync": {
                "synced": row.synced,
                "behind_1_144": row.behind_1_144,
                "behind_145_1008": row.behind_145_1008,
                "far_behind": row.far_behind,
                "ahead_or_invalid": row.ahead_or_invalid
            },
            "protocol_versions": version_rows
                .iter()
                .map(|r| serde_json::json!({
                    "version": r.version,
                    "nodes": r.nodes
                }))
                .collect::<Vec<_>>()
        }))
    }
    pub async fn get_recent_nodes(&self, limit: i64, offset: i64) -> Result<Vec<NodeInfo>> {
        let records = sqlx::query!(
            "SELECT address, soft, country, city, isp, detected, added, incoming
            FROM bnetwork
            WHERE scanned IS NOT NULL
            ORDER BY scanned DESC
            LIMIT $1 OFFSET $2",
            limit,
            offset
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener nodos recientes")?;

        let nodes = records
            .into_iter()
            .map(|r| NodeInfo {
                address: r.address,
                soft: r.soft,
                country: r.country,
                city: r.city,
                isp: r.isp,
                detected: r.detected,
                added: r.added,
                incoming: r.incoming,
            })
            .collect();

        Ok(nodes)
    }
    pub async fn find_node_by_address(&self, address: &str) -> Result<Option<NodeDetail>> {
        let record = sqlx::query!(
            "SELECT address, soft, country, city, isp, detected, added, incoming,
                    type, port, services, protocol_version, start_height, relay,
                    reliability_score, consecutive_failures, asn, region,
                    latitude, longitude, scanned, next_attempt_time
            FROM bnetwork
            WHERE address = $1",
            address
        )
        .fetch_optional(&self.0)
        .await
        .context("Fallo al buscar nodo por dirección")?;

        Ok(record.map(|r| NodeDetail {
            address: r.address,
            soft: r.soft,
            country: r.country,
            city: r.city,
            isp: r.isp,
            detected: r.detected,
            added: r.added,
            incoming: r.incoming,
            node_type: r.r#type,
            port: r.port,
            services: parse_service_flags(r.services.as_deref()),
            protocol_version: r.protocol_version,
            start_height: r.start_height,
            relay: r.relay,
            reliability_score: r.reliability_score,
            consecutive_failures: r.consecutive_failures,
            asn: r.asn,
            region: r.region,
            latitude: r.latitude,
            longitude: r.longitude,
            scanned: r.scanned,
            next_attempt_time: r.next_attempt_time,
        }))
    }

    pub async fn get_archive_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork WHERE services ~ '(NETWORK\||NETWORK\))' AND incoming = TRUE"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);
        Ok(count)
    }

    pub async fn get_ipv4_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork WHERE type = 'ipv4' AND incoming = TRUE"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);
        Ok(count)
    }
    pub async fn get_ipv6_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork WHERE type = 'ipv6' AND incoming = TRUE"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);
        Ok(count)
    }
    pub async fn get_tor_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM bnetwork  WHERE type IN ('onionv2', 'onionv3') AND incoming = TRUE"#
        )
        .fetch_one(&self.0)
        .await?
        .unwrap_or(0);
        Ok(count)
    }
    pub async fn handle_successful_connection(&self, address_with_port: &str) -> Result<()> {
        let now = Utc::now();
        let address_part = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let address_str = address_part
            .trim_matches(|c| c == '[' || c == ']')
            .to_string();

        let node_type_result =
            sqlx::query_scalar!("SELECT type FROM bnetwork WHERE address = $1", address_str)
                .fetch_optional(&self.0)
                .await;

        let node_type: Option<String> = match node_type_result {
            Ok(opt_opt_string) => opt_opt_string.flatten(),
            Err(e) => {
                tracing::error!("Failed to fetch node type for {}: {}", address_str, e);
                return Err(e.into());
            }
        };

        let next_attempt = match node_type.as_deref() {
            Some("onionv2") | Some("onionv3") | Some("i2p") => {
                let mut rng = rand::rng();
                let random_hours = rng.random_range(8..=15);
                let random_minutes = rng.random_range(0..=59);
                now + chrono::Duration::hours(random_hours)
                    + chrono::Duration::minutes(random_minutes)
            }
            _ => now + chrono::Duration::hours(12),
        };

        sqlx::query!(
            r#"
            UPDATE bnetwork 
            SET 
                scanned = $1, 
                incoming = TRUE,
                consecutive_failures = 0,
                reliability_score = reliability_score + 1,
                next_attempt_time = $2
            WHERE address = $3
            "#,
            now,
            next_attempt,
            address_str
        )
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al manejar conexión exitosa para {}",
            address_str
        ))?;

        sqlx::query(
            r#"
            INSERT INTO node_daily (address, day, ok)
            VALUES ($1, (now() AT TIME ZONE 'UTC')::date, 1)
            ON CONFLICT (address, day) DO UPDATE SET ok = node_daily.ok + 1
            "#,
        )
        .bind(&address_str)
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al registrar el éxito diario para {}",
            address_str
        ))?;

        Ok(())
    }

    pub async fn handle_failed_connection(&self, address_with_port: &str) -> Result<()> {
        let address_part = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let address = address_part.trim_matches(|c| c == '[' || c == ']');

        let node_info: Option<(String, i32)> =
            sqlx::query_as("SELECT type, consecutive_failures FROM bnetwork WHERE address = $1")
                .bind(address)
                .fetch_optional(&self.0)
                .await?;

        let (node_type, current_failures) =
            if let Some((fetched_type, fetched_failures)) = node_info {
                (fetched_type, fetched_failures)
            } else {
                tracing::debug!(
                    "Fallo registrado para un nodo no existente en la BBDD: {}",
                    address
                );
                return Ok(());
            };

        // Solo se registra el fallo diario si el nodo es entrante o tiene
        // fiabilidad positiva, para no ensuciar node_daily con nodos que
        // nunca funcionaron. Se evalúa antes del UPDATE para no perder el
        // registro cuando el nodo se elimina por pruning.
        sqlx::query(
            r#"
            INSERT INTO node_daily (address, day, fail)
            SELECT $1, (now() AT TIME ZONE 'UTC')::date, 1
            FROM bnetwork
            WHERE address = $2 AND (incoming OR reliability_score > 0)
            ON CONFLICT (address, day) DO UPDATE SET fail = node_daily.fail + 1
            "#,
        )
        .bind(address)
        .bind(address)
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al registrar el fallo diario para {}",
            address
        ))?;

        let new_failures = current_failures + 1;

        let next_attempt = {
            let mut rng = rand::rng();
            let random_seconds = rng.random_range((4 * 60 * 60)..=(24 * 60 * 60));
            Utc::now() + chrono::Duration::seconds(random_seconds)
        };

        let set_incoming: Option<bool> = if new_failures >= 3 { Some(false) } else { None };
        let now = Utc::now();
        sqlx::query!(
            r#"
                UPDATE bnetwork SET
                    consecutive_failures = $1,
                    reliability_score = reliability_score - 1,
                    next_attempt_time = $2,
                    incoming = COALESCE($3, incoming),
                    scanned = $4
                WHERE address = $5
                "#,
            new_failures,
            next_attempt,
            set_incoming,
            now,
            address
        )
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al actualizar estado tras fallo para {}",
            address
        ))?;

        if node_type.contains("onion") && new_failures >= 3 {
            tracing::warn!(
                "[Pruning] El nodo Tor {} ha fallado {} veces. Eliminando de la BBDD.",
                address,
                new_failures
            );
            sqlx::query!("DELETE FROM bnetwork WHERE address = $1", address)
                .execute(&self.0)
                .await
                .context(format!("Fallo al borrar nodo Tor {}", address))?;
        }

        Ok(())
    }

    pub async fn get_node_uptime(&self, address: &str) -> Result<NodeUptime> {
        let aggregates = sqlx::query_as::<_, NodeUptimeAggregates>(
            r#"
            WITH cutoff AS (
                SELECT (now() AT TIME ZONE 'UTC')::date AS today
            )
            SELECT
                COALESCE(SUM(nd.ok) FILTER (WHERE nd.day >= c.today - 1), 0)::bigint AS ok_24h,
                COALESCE(SUM(nd.ok + nd.fail) FILTER (WHERE nd.day >= c.today - 1), 0)::bigint AS total_24h,
                COALESCE(SUM(nd.ok) FILTER (WHERE nd.day >= c.today - 6), 0)::bigint AS ok_7d,
                COALESCE(SUM(nd.ok + nd.fail) FILTER (WHERE nd.day >= c.today - 6), 0)::bigint AS total_7d,
                COALESCE(SUM(nd.ok), 0)::bigint AS ok_30d,
                COALESCE(SUM(nd.ok + nd.fail), 0)::bigint AS total_30d
            FROM node_daily nd
            CROSS JOIN cutoff c
            WHERE nd.address = $1 AND nd.day >= c.today - 29
            "#,
        )
        .bind(address)
        .fetch_one(&self.0)
        .await
        .context(format!(
            "Fallo al obtener el uptime agregado para {}",
            address
        ))?;

        let daily_rows = sqlx::query_as::<_, NodeUptimeDailyRow>(
            r#"
            SELECT to_char(gs.day, 'YYYY-MM-DD') AS day,
                   COALESCE(nd.ok, 0)::bigint AS ok,
                   COALESCE(nd.fail, 0)::bigint AS fail
            FROM generate_series(
                     ((now() AT TIME ZONE 'UTC')::date - 29)::timestamp,
                     (now() AT TIME ZONE 'UTC')::date::timestamp,
                     '1 day'::interval
                 ) AS gs(day)
            LEFT JOIN node_daily nd ON nd.address = $1 AND nd.day = gs.day::date
            ORDER BY gs.day
            "#,
        )
        .bind(address)
        .fetch_all(&self.0)
        .await
        .context(format!(
            "Fallo al obtener el desglose diario para {}",
            address
        ))?;

        Ok(NodeUptime {
            uptime_24h: uptime_pct(aggregates.ok_24h, aggregates.total_24h),
            uptime_7d: uptime_pct(aggregates.ok_7d, aggregates.total_7d),
            uptime_30d: uptime_pct(aggregates.ok_30d, aggregates.total_30d),
            checks_30d: aggregates.total_30d,
            daily: daily_rows
                .into_iter()
                .map(|r| NodeUptimeDay {
                    day: r.day,
                    ok: r.ok,
                    fail: r.fail,
                })
                .collect(),
        })
    }

    pub async fn get_software_version_stats(&self) -> Result<Vec<SoftwareVersionStat>> {
        let stats = sqlx::query_as!(
            SoftwareVersionStat,
            r#"
            SELECT soft, COUNT(*) as node_count
            FROM bnetwork
            WHERE soft IS NOT NULL AND soft != '' AND incoming = TRUE
            GROUP BY soft
            ORDER BY node_count DESC
            "#
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener estadísticas de versiones de software")?;

        Ok(stats)
    }

    pub async fn get_top_software_stats(&self) -> Result<Vec<SoftwareCount>> {
        let stats = sqlx::query_as!(
            SoftwareCount,
            r#"
            SELECT
                soft,
                COUNT(*) as "node_count!"
            FROM bnetwork
            WHERE soft IS NOT NULL AND soft != '' AND incoming = TRUE
            GROUP BY soft
            ORDER BY COUNT(*) DESC
            LIMIT 10
            "#
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener top 10 estadísticas de software")?;

        Ok(stats)
    }

    /// Conteo de nodos entrantes por user agent (`soft`), tal cual lo usa
    /// `common::aggregate_software_stats` para construir /api/v2/software.
    pub async fn get_incoming_soft_counts(&self) -> Result<Vec<(Option<String>, i64)>> {
        let rows = sqlx::query(
            "SELECT soft, COUNT(*) AS node_count FROM bnetwork WHERE incoming GROUP BY soft",
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener los conteos de software de los nodos entrantes")?;

        Ok(rows
            .iter()
            .map(|row| {
                (
                    row.get::<Option<String>, _>("soft"),
                    row.get::<i64, _>("node_count"),
                )
            })
            .collect())
    }

    pub async fn get_historical_stats_by_range(&self, range: &str) -> Result<Vec<HourlyStat>> {
        let (interval, filter_condition) = match range {
            "1w" => ("'7 days'", "EXTRACT(HOUR FROM snapshot_time) % 6 = 0"),
            "1m" => ("'1 month'", "EXTRACT(HOUR FROM snapshot_time) = 0"),
            "1y" => (
                "'1 year'",
                "EXTRACT(DOW FROM snapshot_time) = 0 AND EXTRACT(HOUR FROM snapshot_time) = 0",
            ),
            _ => ("'24 hours'", "TRUE"),
        };

        let query = format!(
            r#"
            SELECT 
                snapshot_time, 
                total_nodes, 
                incoming_nodes, 
                archive_nodes, 
                ipv4_nodes, 
                ipv6_nodes, 
                onion_nodes, 
                top_software
            FROM hourly_stats
            WHERE snapshot_time > NOW() - INTERVAL {} 
            AND {}
            ORDER BY snapshot_time ASC
            "#,
            interval, filter_condition
        );

        let stats = sqlx::query_as::<_, HourlyStat>(&query)
            .fetch_all(&self.0)
            .await
            .context("Fallo al obtener estadísticas históricas por rango")?;

        Ok(stats)
    }

    pub async fn update_inbound_node_info(
        &self,
        address_with_port: &str,
        agent: &str,
        services: &str,
        protocol_version: i32,
        start_height: i32,
        relay: bool,
    ) -> Result<()> {
        let address_part = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let address_str = address_part
            .trim_matches(|c| c == '[' || c == ']')
            .to_string();

        sqlx::query!(
            r#"
            UPDATE bnetwork
            SET
                soft = $1,
                services = $2,
                protocol_version = $3,
                start_height = $4,
                relay = $5
            WHERE address = $6
            "#,
            agent,
            services,
            protocol_version,
            start_height,
            relay,
            address_str
        )
        .execute(&self.0)
        .await
        .context(format!(
            "Fallo al actualizar info (inbound) para {}",
            address_str
        ))?;

        Ok(())
    }
    pub async fn get_incoming_stats_by_protocol(&self) -> Result<Vec<ProtocolStats>> {
        let mut final_stats: Vec<ProtocolStats> = Vec::new();

        let simple_protocols = vec!["ipv4", "ipv6", "i2p", "cjdns", "yggdrasil"];

        for proto in simple_protocols {
            let total = sqlx::query_scalar!(
                "SELECT COUNT(*) FROM bnetwork WHERE incoming = TRUE AND type = $1",
                proto
            )
            .fetch_one(&self.0)
            .await?
            .unwrap_or(0);

            let clients = sqlx::query_as!(
                ClientCount,
                r#"
                    SELECT soft as "client", COUNT(*) as "count!"
                    FROM bnetwork
                    WHERE 
                        incoming = TRUE 
                        AND type = $1 
                        AND soft IS NOT NULL AND soft != ''
                    GROUP BY soft 
                    ORDER BY COUNT(*) DESC
                    LIMIT 10
                    "#,
                proto
            )
            .fetch_all(&self.0)
            .await?;

            final_stats.push(ProtocolStats {
                protocol: proto.to_string(),
                total_nodes: total,
                top_clients: clients,
            });
        }

        let onion_total = sqlx::query_scalar!(
                "SELECT COUNT(*) FROM bnetwork WHERE incoming = TRUE AND type IN ('onionv2', 'onionv3')"
            )
            .fetch_one(&self.0)
            .await?
            .unwrap_or(0);

        let onion_clients = sqlx::query_as!(
            ClientCount,
            r#"
                SELECT soft as "client", COUNT(*) as "count!"
                FROM bnetwork
                WHERE 
                    incoming = TRUE 
                    AND type IN ('onionv2', 'onionv3') 
                    AND soft IS NOT NULL AND soft != ''
                GROUP BY soft 
                ORDER BY COUNT(*) DESC
                LIMIT 10
                "#
        )
        .fetch_all(&self.0)
        .await?;

        final_stats.push(ProtocolStats {
            protocol: "onion".to_string(),
            total_nodes: onion_total,
            top_clients: onion_clients,
        });

        Ok(final_stats)
    }

    pub async fn batch_upsert_addrv2_nodes(&self, nodes: &[DiscoveredNode]) -> Result<()> {
        if nodes.is_empty() {
            return Ok(());
        }

        let mut types = Vec::with_capacity(nodes.len());
        let mut addresses = Vec::with_capacity(nodes.len());
        let mut ports = Vec::with_capacity(nodes.len());
        let mut services = Vec::with_capacity(nodes.len());

        for node in nodes {
            types.push(node.addr_type.clone());
            addresses.push(node.addr_str.clone());
            ports.push(node.port as i32);
            services.push(node.services.clone());
        }
        let now = Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO bnetwork (address, type, port, services, added, detected)
            SELECT 
                u.address, 
                u.type, 
                u.port, 
                u.services, 
                $5,
                $5
            FROM UNNEST(
                $1::text[], $2::text[], $3::int4[], $4::text[]
            ) AS u(address, type, port, services)
            ON CONFLICT (address) DO UPDATE SET
                detected = $5
            "#,
            &addresses[..],
            &types[..],
            &ports[..],
            &services[..],
            now
        )
        .execute(&self.0)
        .await?;

        Ok(())
    }
    pub async fn get_incoming_nodes_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(r#"SELECT COUNT(*) FROM bnetwork WHERE incoming = TRUE"#)
            .fetch_one(&self.0)
            .await?
            .unwrap_or(0);
        Ok(count)
    }

    pub async fn search_nodes(&self, query: &str) -> Result<Vec<NodeInfo>> {
        let pattern = format!("%{}%", query);
        let records = sqlx::query!(
            "SELECT address, soft, country, city, isp, detected, added, incoming
            FROM bnetwork
            WHERE address ILIKE $1 OR soft ILIKE $1
            ORDER BY detected DESC NULLS LAST
            LIMIT 50",
            pattern
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al buscar nodos")?;

        let nodes = records
            .into_iter()
            .map(|r| NodeInfo {
                address: r.address,
                soft: r.soft,
                country: r.country,
                city: r.city,
                isp: r.isp,
                detected: r.detected,
                added: r.added,
                incoming: r.incoming,
            })
            .collect();

        Ok(nodes)
    }

    pub async fn get_software_history_by_range(
        &self,
        range: &str,
    ) -> Result<serde_json::Value> {
        let (interval, filter_condition) = match range {
            "1w" => ("'7 days'", "EXTRACT(HOUR FROM snapshot_time) % 6 = 0"),
            "1m" => ("'1 month'", "EXTRACT(HOUR FROM snapshot_time) = 0"),
            "1y" => (
                "'1 year'",
                "EXTRACT(DOW FROM snapshot_time) = 0 AND EXTRACT(HOUR FROM snapshot_time) = 0",
            ),
            _ => ("'24 hours'", "TRUE"),
        };

        // First, check if we have any data at all
        let count_query = "SELECT COUNT(*) FROM hourly_stats";
        let total_count: i64 = sqlx::query_scalar(count_query)
            .fetch_one(&self.0)
            .await
            .unwrap_or(0);
        
        tracing::info!("[SoftwareHistory] Total hourly_stats rows: {}", total_count);

        let query = format!(
            r#"
            SELECT 
                snapshot_time, 
                total_nodes, 
                incoming_nodes, 
                archive_nodes, 
                ipv4_nodes, 
                ipv6_nodes, 
                onion_nodes, 
                top_software
            FROM hourly_stats
            WHERE snapshot_time > NOW() - INTERVAL {} 
            AND {}
            ORDER BY snapshot_time ASC
            "#,
            interval, filter_condition
        );

        let rows = sqlx::query_as::<_, HourlyStat>(&query)
            .fetch_all(&self.0)
            .await
            .context("Fallo al obtener historial de software")?;

        tracing::info!("[SoftwareHistory] Found {} rows for range: {}", rows.len(), range);

        if rows.is_empty() {
            return Ok(serde_json::json!({
                "timestamps": [],
                "software": [],
                "debug": {
                    "total_rows_in_table": total_count,
                    "range": range,
                    "message": "No data found for the specified range"
                }
            }));
        }

        let timestamps: Vec<String> = rows
            .iter()
            .map(|row| row.snapshot_time.to_rfc3339())
            .collect();

        // Check if we have top_software data
        let rows_with_software = rows.iter().filter(|r| r.top_software.is_some()).count();
        tracing::info!("[SoftwareHistory] Rows with top_software data: {}", rows_with_software);

        let mut all_software: std::collections::HashSet<String> = std::collections::HashSet::new();
        for row in &rows {
            if let Some(ref top_sw) = row.top_software {
                if let Some(arr) = top_sw.as_array() {
                    for item in arr {
                        if let Some(name) = item.get("soft").and_then(|s| s.as_str()) {
                            all_software.insert(name.to_string());
                        }
                    }
                }
            }
        }

        tracing::info!("[SoftwareHistory] Found {} unique software clients", all_software.len());

        if all_software.is_empty() {
            return Ok(serde_json::json!({
                "timestamps": timestamps,
                "software": [],
                "debug": {
                    "message": "No software data found in top_software field",
                    "rows_with_software": rows_with_software,
                    "total_rows": rows.len()
                }
            }));
        }

        let software: Vec<serde_json::Value> = all_software
            .into_iter()
            .map(|name| {
                let counts: Vec<i64> = rows
                    .iter()
                    .map(|row| {
                        if let Some(ref top_sw) = row.top_software {
                            if let Some(arr) = top_sw.as_array() {
                                arr.iter()
                                    .find(|item| {
                                        item.get("soft").and_then(|s| s.as_str()) == Some(&name)
                                    })
                                    .and_then(|item| {
                                        item.get("node_count").and_then(|c| c.as_i64())
                                    })
                                    .unwrap_or(0)
                            } else {
                                0
                            }
                        } else {
                            0
                        }
                    })
                    .collect();

                serde_json::json!({
                    "name": name,
                    "counts": counts
                })
            })
            .collect();

        Ok(serde_json::json!({
            "timestamps": timestamps,
            "software": software
        }))
    }
}

/// Porcentaje de `part` sobre `total`, redondeado a un decimal. Devuelve 0.0
/// si no hay nodos geolocalizados para evitar una división por cero.
fn share_pct(part: i64, total: i64) -> f64 {
    if total <= 0 {
        return 0.0;
    }
    ((part as f64 / total as f64) * 100.0 * 10.0).round() / 10.0
}

/// Porcentaje de aciertos `ok` sobre el total de comprobaciones, redondeado
/// a un decimal. Devuelve `None` si no hay comprobaciones registradas.
fn uptime_pct(ok: i64, total: i64) -> Option<f64> {
    if total <= 0 {
        return None;
    }
    Some(((ok as f64 / total as f64) * 100.0 * 10.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::{parse_service_flags, share_pct, uptime_pct, Database};

    #[test]
    fn parse_service_flags_extracts_flag_names() {
        assert_eq!(
            parse_service_flags(Some("ServiceFlags(NETWORK|WITNESS)")),
            vec!["NETWORK".to_string(), "WITNESS".to_string()]
        );
        assert_eq!(
            parse_service_flags(Some("ServiceFlags(NETWORK)")),
            vec!["NETWORK".to_string()]
        );
    }

    #[test]
    fn parse_service_flags_handles_empty_values() {
        assert!(parse_service_flags(None).is_empty());
        assert!(parse_service_flags(Some("ServiceFlags(NONE)")).is_empty());
        assert!(parse_service_flags(Some("texto inesperado")).is_empty());
        assert!(parse_service_flags(Some("")).is_empty());
    }

    #[test]
    fn share_pct_rounds_to_one_decimal() {
        assert_eq!(share_pct(123, 1000), 12.3);
        assert_eq!(share_pct(321, 9171), 3.5);
        assert_eq!(share_pct(1, 3), 33.3);
        assert_eq!(share_pct(1000, 1000), 100.0);
    }

    #[test]
    fn share_pct_handles_zero_total() {
        assert_eq!(share_pct(0, 0), 0.0);
        assert_eq!(share_pct(123, 0), 0.0);
        assert_eq!(share_pct(0, 50), 0.0);
    }

    #[test]
    fn uptime_pct_rounds_to_one_decimal() {
        assert_eq!(uptime_pct(1, 3), Some(33.3));
        assert_eq!(uptime_pct(123, 1000), Some(12.3));
        assert_eq!(uptime_pct(1, 7), Some(14.3));
        assert_eq!(uptime_pct(7, 7), Some(100.0));
    }

    #[test]
    fn uptime_pct_returns_none_without_checks() {
        assert_eq!(uptime_pct(0, 0), None);
        assert_eq!(uptime_pct(5, 0), None);
        assert_eq!(uptime_pct(0, 10), Some(0.0));
    }

    #[tokio::test]
    async fn node_uptime_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS node_daily (address TEXT NOT NULL, day DATE NOT NULL, ok INTEGER NOT NULL DEFAULT 0, fail INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (address, day))",
        )
        .execute(&db.0)
        .await
        .expect("tabla node_daily");

        let addr = "smoke-test-node-34";
        let today = chrono::Utc::now().date_naive();
        let today_str = today.format("%Y-%m-%d").to_string();
        let first_day_str = (today - chrono::Duration::days(29))
            .format("%Y-%m-%d")
            .to_string();

        sqlx::query("DELETE FROM node_daily WHERE address = $1")
            .bind(addr)
            .execute(&db.0)
            .await
            .unwrap();

        // éxito hoy y ayer, fallo hoy (sumado a la fila de hoy), y una fila vieja para la retención
        sqlx::query(
            "INSERT INTO node_daily (address, day, ok) VALUES ($1, (now() AT TIME ZONE 'UTC')::date, 1) ON CONFLICT (address, day) DO UPDATE SET ok = node_daily.ok + 1",
        )
        .bind(addr)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, ok) VALUES ($1, (now() AT TIME ZONE 'UTC')::date - 1, 1)",
        )
        .bind(addr)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, fail) VALUES ($1, (now() AT TIME ZONE 'UTC')::date, 2) ON CONFLICT (address, day) DO UPDATE SET fail = node_daily.fail + 2",
        )
        .bind(addr)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, fail) VALUES ($1, (now() AT TIME ZONE 'UTC')::date - 41, 9)",
        )
        .bind(addr)
        .execute(&db.0)
        .await
        .unwrap();

        // nodo sin datos: payload vacío (30 días), sin errores
        let empty = db.get_node_uptime("no-existe-34").await.expect("uptime vacio");
        assert_eq!(empty.daily.len(), 30);
        assert!(empty.daily.iter().all(|d| d.ok == 0 && d.fail == 0));
        assert_eq!(empty.checks_30d, 0);
        assert_eq!(empty.uptime_24h, None);
        assert_eq!(empty.uptime_7d, None);
        assert_eq!(empty.uptime_30d, None);

        // sin fila en bnetwork: el INSERT...SELECT condicional no inserta nada
        let fail_select = |db: &Database| {
            sqlx::query(
                "INSERT INTO node_daily (address, day, fail) SELECT $1, (now() AT TIME ZONE 'UTC')::date, 1 FROM bnetwork WHERE address = $2 AND (incoming OR reliability_score > 0) ON CONFLICT (address, day) DO UPDATE SET fail = node_daily.fail + 1",
            )
            .bind(addr)
            .bind(addr)
        };
        let res = fail_select(&db).execute(&db.0).await.unwrap();
        assert_eq!(res.rows_affected(), 0);

        let uptime = db.get_node_uptime(addr).await.expect("uptime");
        assert_eq!(uptime.daily.len(), 30);
        assert_eq!(uptime.daily.first().unwrap().day, first_day_str);
        assert_eq!(uptime.daily.last().unwrap().day, today_str);
        let last = uptime.daily.last().unwrap();
        assert_eq!(last.ok, 1);
        assert_eq!(last.fail, 2);
        assert_eq!(uptime.checks_30d, 4); // la fila de hace 41 días no cuenta
        assert_eq!(uptime.uptime_24h, Some(50.0)); // ok=2 (hoy+ayer), total=4
        assert_eq!(uptime.uptime_7d, Some(50.0));
        assert_eq!(uptime.uptime_30d, Some(50.0));

        // con nodo entrante en bnetwork: inserta y suma sobre el conflicto
        sqlx::query("INSERT INTO bnetwork (address, incoming) VALUES ($1, TRUE)")
            .bind(addr)
            .execute(&db.0)
            .await
            .unwrap();
        let res = fail_select(&db).execute(&db.0).await.unwrap();
        assert_eq!(res.rows_affected(), 1); // ON CONFLICT DO UPDATE cuenta como 1
        let uptime = db.get_node_uptime(addr).await.expect("uptime");
        assert_eq!(uptime.daily.last().unwrap().fail, 3);
        assert_eq!(uptime.checks_30d, 5);
        assert_eq!(uptime.uptime_24h, Some(40.0)); // 2/5

        // nodo no entrante y sin fiabilidad: no se registra
        sqlx::query(
            "UPDATE bnetwork SET incoming = FALSE, reliability_score = 0 WHERE address = $1",
        )
        .bind(addr)
        .execute(&db.0)
        .await
        .unwrap();
        let res = fail_select(&db).execute(&db.0).await.unwrap();
        assert_eq!(res.rows_affected(), 0);
        let uptime = db.get_node_uptime(addr).await.expect("uptime");
        assert_eq!(uptime.daily.last().unwrap().fail, 3);

        // retención: borra filas de hace más de 40 días
        db.clean_node_daily().await.expect("clean_node_daily");
        let old_rows: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM node_daily WHERE address = $1 AND day < (now() AT TIME ZONE 'UTC')::date - 40",
        )
        .bind(addr)
        .fetch_one(&db.0)
        .await
        .unwrap();
        assert_eq!(old_rows, 0);

        sqlx::query("DELETE FROM node_daily WHERE address = $1")
            .bind(addr)
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM bnetwork WHERE address = $1")
            .bind(addr)
            .execute(&db.0)
            .await
            .unwrap();
    }
}
