use anyhow::{Context, Result};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::Row;
use std::collections::HashMap;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scanned: Option<chrono::DateTime<chrono::Utc>>,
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

/// Anuncio de un bloque: cuándo lo anunció un peer observado desde un punto
/// de vista (vantage) concreto de Crawly.
#[derive(Debug, Clone)]
pub struct BlockAnnouncement {
    pub block_hash: String,
    pub vantage: String,
    pub peer: String,
    pub network: String,
    pub software: Option<String>,
    pub announced_at: chrono::DateTime<chrono::Utc>,
}

/// Fila del export CSV público: los datos de un nodo alcanzable tal y como
/// se vuelcan en /api/v2/export/nodes.csv.
pub struct ExportNode {
    pub address: String,
    pub port: Option<i32>,
    pub node_type: Option<String>,
    pub soft: Option<String>,
    pub protocol_version: Option<i32>,
    pub services: Option<String>,
    pub start_height: Option<i32>,
    pub country: Option<String>,
    pub asn: Option<String>,
    pub isp: Option<String>,
    pub added: Option<chrono::DateTime<chrono::Utc>>,
    pub detected: Option<chrono::DateTime<chrono::Utc>>,
}

/// Convierte el texto "ServiceFlags(A|B|C)" de la columna `services` en una
/// lista de nombres de flags. Devuelve una lista vacía si el valor es nulo,
/// "ServiceFlags(NONE)" o no tiene el formato esperado.
pub(crate) fn parse_service_flags(services: Option<&str>) -> Vec<String> {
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

/// Devuelve la clave de prefijo de red de una dirección para agrupar
/// posibles clústeres: IPv4 /24 (tres primeros octetos) o IPv6 /48 (tres
/// primeros hextets de la dirección expandida). Devuelve `None` si la
/// dirección no es una IPv4/IPv6 válida.
pub(crate) fn cluster_key(address: &str) -> Option<String> {
    let addr: IpAddr = address.trim().parse().ok()?;
    match addr {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            Some(format!(
                "{}.{}.{}.0/24",
                octets[0], octets[1], octets[2]
            ))
        }
        IpAddr::V6(v6) => {
            let segments = v6.segments();
            Some(format!("{:x}:{:x}:{:x}::/48", segments[0], segments[1], segments[2]))
        }
    }
}

/// Devuelve la clave más frecuente de `counts`; en caso de empate gana la
/// que sería primero en orden alfabético, para que el resultado sea
/// determinista. Devuelve `None` si el mapa está vacío.
fn most_common(counts: &HashMap<String, i64>) -> Option<String> {
    counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(key, _)| key.clone())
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
    pub measured: i64,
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

/// Conteo de eventos por tipo en una ventana (últimas 24 h en
/// /api/v2/events/stats).
#[derive(Serialize, Debug, Default, Clone, Copy, PartialEq)]
pub struct EventKindCounts {
    pub down: i64,
    pub up: i64,
    pub soft: i64,
}

/// Payload de /api/v2/events/stats: eventos por tipo en las últimas 24 h y
/// total almacenado. Con la tabla vacía devuelve ceros, nunca un error.
#[derive(Serialize, Debug, Default, Clone, Copy, PartialEq)]
pub struct EventStats {
    pub last_24h: EventKindCounts,
    pub total: i64,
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

    /// Retención de network_snapshots: se conservan todos los snapshots de los
    /// últimos 90 días y, para los más antiguos, solo el primero de cada día
    /// UTC.
    pub async fn clean_network_snapshots(&self) -> Result<()> {
        let result = sqlx::query(
            r#"
            DELETE FROM network_snapshots ns
            WHERE ns.snapshot_time < NOW() - INTERVAL '90 days'
              AND (
                  SELECT MIN(o.snapshot_time)
                  FROM network_snapshots o
                  WHERE (o.snapshot_time AT TIME ZONE 'UTC')::date
                      = (ns.snapshot_time AT TIME ZONE 'UTC')::date
              ) < ns.snapshot_time
            "#,
        )
        .execute(&self.0)
        .await
        .context("Error al limpiar la BBDD (clean_network_snapshots)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de network_snapshots completada. Se eliminaron {} snapshots antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    /// Retención de inbound_peers: se conservan los registros de los últimos
    /// 40 días y se eliminan los más antiguos.
    pub async fn clean_inbound_peers(&self) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM inbound_peers WHERE day < (now() AT TIME ZONE 'UTC')::date - 90",
        )
        .execute(&self.0)
        .await
        .context("Error al limpiar la BBDD (clean_inbound_peers)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de inbound_peers completada. Se eliminaron {} registros antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    /// Retención de address_events: se conservan los eventos de los últimos
    /// 90 días y se eliminan los más antiguos.
    pub async fn clean_address_events(&self) -> Result<()> {
        let result =
            sqlx::query("DELETE FROM address_events WHERE at < NOW() - INTERVAL '90 days'")
                .execute(&self.0)
                .await
                .context("Error al limpiar la BBDD (clean_address_events)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de address_events completada. Se eliminaron {} eventos antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    /// Inserta anuncios de bloques en lotes con una sola sentencia (UNNEST
    /// de arrays), ignorando los que ya existieran (ON CONFLICT DO
    /// NOTHING). Devuelve el número de filas insertadas; con una lista
    /// vacía no toca la base de datos.
    pub async fn insert_block_announcements(
        &self,
        rows: &[BlockAnnouncement],
    ) -> Result<u64> {
        if rows.is_empty() {
            return Ok(0);
        }

        let block_hashes: Vec<&str> =
            rows.iter().map(|r| r.block_hash.as_str()).collect();
        let vantages: Vec<&str> = rows.iter().map(|r| r.vantage.as_str()).collect();
        let peers: Vec<&str> = rows.iter().map(|r| r.peer.as_str()).collect();
        let networks: Vec<&str> = rows.iter().map(|r| r.network.as_str()).collect();
        let softwares: Vec<Option<&str>> =
            rows.iter().map(|r| r.software.as_deref()).collect();
        let announced_ats: Vec<chrono::DateTime<chrono::Utc>> =
            rows.iter().map(|r| r.announced_at).collect();

        let result = sqlx::query(
            r#"
            INSERT INTO block_announcements (block_hash, vantage, peer, network, software, announced_at)
            SELECT
                unnest($1::text[]),
                unnest($2::text[]),
                unnest($3::text[]),
                unnest($4::text[]),
                unnest($5::text[]),
                unnest($6::timestamptz[])
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(&block_hashes)
        .bind(&vantages)
        .bind(&peers)
        .bind(&networks)
        .bind(&softwares)
        .bind(&announced_ats)
        .execute(&self.0)
        .await
        .context("Error al insertar anuncios de bloques (insert_block_announcements)")?;

        Ok(result.rows_affected())
    }

    /// Retención de block_announcements: se conservan los anuncios de los
    /// últimos 30 días y se eliminan los más antiguos.
    pub async fn clean_block_announcements(&self) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM block_announcements WHERE announced_at < NOW() - INTERVAL '30 days'",
        )
        .execute(&self.0)
        .await
        .context("Error al limpiar la BBDD (clean_block_announcements)")?;

        tracing::info!(
            "[Mantenimiento] Limpieza de block_announcements completada. Se eliminaron {} anuncios antiguos.",
            result.rows_affected()
        );

        Ok(())
    }

    /// Selecciona peers candidatos para observar anuncios de bloques:
    /// de la red indicada, entrantes, sin fallos consecutivos y escaneados
    /// recientemente, en orden aleatorio.
    pub async fn select_watch_peers(
        &self,
        network: &str,
        limit: i64,
    ) -> Result<Vec<(String, i32, Option<String>)>> {
        let peers = sqlx::query_as::<_, (String, i32, Option<String>)>(
            r#"
            SELECT address, port, soft
            FROM bnetwork
            WHERE type = $1
              AND incoming = TRUE
              AND port IS NOT NULL
              AND consecutive_failures = 0
              AND scanned > NOW() - INTERVAL '6 hours'
            ORDER BY random()
            LIMIT $2
            "#,
        )
        .bind(network)
        .bind(limit)
        .fetch_all(&self.0)
        .await
        .context("Error al seleccionar peers para observar (select_watch_peers)")?;

        Ok(peers)
    }

    /// Conteo de eventos de `address_events` para /api/v2/events/stats: los
    /// últimos 24 h por tipo y el total almacenado. Se calcula bajo demanda
    /// (el índice sobre `at` lo hace barato); con la tabla vacía devuelve
    /// ceros, nunca un error.
    pub async fn get_event_stats(&self) -> Result<EventStats> {
        let last_24h = sqlx::query(
            r#"
            SELECT
                COUNT(*) FILTER (WHERE kind = 'down') AS down,
                COUNT(*) FILTER (WHERE kind = 'up') AS up,
                COUNT(*) FILTER (WHERE kind = 'soft') AS soft
            FROM address_events
            WHERE at >= NOW() - INTERVAL '24 hours'
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Error al obtener las estadísticas de eventos (get_event_stats)")?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM address_events")
            .fetch_one(&self.0)
            .await
            .context("Error al contar los eventos (get_event_stats)")?;

        Ok(EventStats {
            last_24h: EventKindCounts {
                down: last_24h.get("down"),
                up: last_24h.get("up"),
                soft: last_24h.get("soft"),
            },
            total,
        })
    }

    /// Direcciones IPv4/IPv6 en orden, a partir de `after` (repaso de GeoIP).
    pub async fn ip_addresses_after(&self, after: &str, limit: i64) -> Result<Vec<String>> {
        let rows = sqlx::query_scalar::<_, String>(
            "SELECT address FROM bnetwork WHERE type LIKE '%ipv%' AND address > $1 ORDER BY address LIMIT $2",
        )
        .bind(after)
        .bind(limit)
        .fetch_all(&self.0)
        .await
        .context("Fallo al leer direcciones para el repaso de GeoIP")?;
        Ok(rows)
    }

    /// Actualiza la geolocalización solo si cambió el país o el proveedor
    /// (o falta). Devuelve true si se escribió.
    pub async fn refresh_ip_info(
        &self,
        ip: &str,
        country: &str,
        city: &str,
        latitude: f32,
        longitude: f32,
        isp: &str,
        asn: &str,
    ) -> Result<bool> {
        let res = sqlx::query(
            "UPDATE bnetwork SET country = $1, city = $2, latitude = $3, longitude = $4, isp = $5, asn = $6
             WHERE address = $7
               AND (country IS DISTINCT FROM $1 OR isp IS DISTINCT FROM $5 OR asn IS DISTINCT FROM $6)",
        )
        .bind(country)
        .bind(city)
        .bind(latitude)
        .bind(longitude)
        .bind(isp)
        .bind(asn)
        .bind(ip)
        .execute(&self.0)
        .await
        .context("Fallo al regeolocalizar")?;
        Ok(res.rows_affected() > 0)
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

        // La CTE lee el soft anterior en la misma sentencia (bloqueando la
        // fila) para detectar el cambio de versión sin condiciones de
        // carrera; PostgreSQL 16 no tiene OLD en RETURNING.
        let old_row = sqlx::query(
            r#"
            WITH old AS (
                SELECT soft FROM bnetwork WHERE address = $7 FOR UPDATE
            )
            UPDATE bnetwork
            SET
                scanned = $1,
                soft = $2,
                services = $3,
                protocol_version = $4,
                start_height = $5,
                relay = $6
            WHERE address = $7
            RETURNING (SELECT soft FROM old) AS old_soft
            "#,
        )
        .bind(now)
        .bind(agent)
        .bind(services)
        .bind(protocol_version)
        .bind(start_height)
        .bind(relay)
        .bind(address_str)
        .fetch_optional(&self.0)
        .await
        .context(format!(
            "Fallo al actualizar info del handshake para {}",
            address_str
        ))?;

        let old_soft: Option<String> = old_row
            .as_ref()
            .and_then(|row| row.get::<Option<String>, _>("old_soft"));
        if let Some(old_soft) = old_soft {
            if !old_soft.is_empty() && old_soft != agent {
                self.record_soft_change_event(address_str, &old_soft, agent)
                    .await;
            }
        }

        Ok(())
    }

    /// Registra el evento 'soft' (cambio de user agent) de una dirección con
    /// el detalle "old -> new". Nunca falla la recolección: un error de
    /// inserción se registra en debug y se ignora.
    async fn record_soft_change_event(&self, address: &str, old_agent: &str, new_agent: &str) {
        let detail = soft_change_detail(old_agent, new_agent);
        if let Err(e) = sqlx::query(
            "INSERT INTO address_events (address, kind, detail) VALUES ($1, 'soft', $2)",
        )
        .bind(address)
        .bind(detail)
        .execute(&self.0)
        .await
        {
            tracing::debug!(
                "No se pudo registrar el evento 'soft' para {}: {}",
                address,
                e
            );
        }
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
                -- Punta de la cadena: percentil 0.9 de la altura que dieron los
                -- nodos visitados en las últimas 2 h (si no hay, de todos).
                SELECT COALESCE(
                    (SELECT percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height)
                     FROM bnetwork
                     WHERE incoming = TRUE AND start_height > 0
                       AND scanned >= now() - INTERVAL '2 hours'),
                    (SELECT percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height)
                     FROM bnetwork
                     WHERE incoming = TRUE AND start_height > 0)
                ) AS h
            ), bucket_tip AS MATERIALIZED (
                -- Punta en cada tramo de 10 min: percentil 0.9 de la altura que
                -- dieron los nodos visitados con éxito en ese tramo. Así no se
                -- supone un bloque cada 600 s (los bloques a veces van lentos).
                SELECT date_bin('10 minutes', scanned, TIMESTAMPTZ '2000-01-01') AS bucket,
                       percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height) AS h,
                       COUNT(*) AS n
                FROM bnetwork
                WHERE incoming = TRUE AND start_height > 0 AND consecutive_failures = 0
                GROUP BY 1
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
                -- Solo se mide la altura de los nodos cuya última visita fue un
                -- éxito: tras un fallo, scanned es la hora del fallo y la
                -- altura guardada es de antes.
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0) AS "measured!",
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0
                                 AND a.lag BETWEEN -a.tol AND a.tol) AS "synced!",
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0
                                 AND a.lag > a.tol AND a.lag <= 144) AS "behind_1_144!",
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0
                                 AND a.lag BETWEEN 145 AND 1008) AS "behind_145_1008!",
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0
                                 AND a.lag > 1008) AS "far_behind!",
                COUNT(*) FILTER (WHERE b.start_height > 0 AND b.consecutive_failures = 0
                                 AND (a.lag IS NULL OR a.lag < -a.tol)) AS "ahead_or_invalid!"
            FROM bnetwork b
            CROSS JOIN tip t
            LEFT JOIN bucket_tip bt
                ON bt.bucket = date_bin('10 minutes', b.scanned, TIMESTAMPTZ '2000-01-01')
               AND bt.n >= 20
            CROSS JOIN LATERAL (
                -- start_height es la altura en la última visita: se compara con
                -- la punta de ese mismo tramo de 10 min (tolerancia de 3 bloques).
                -- Si el tramo tiene pocos nodos, se estima como antes (~1 bloque
                -- cada 600 s, con tolerancia creciente).
                SELECT
                    (COALESCE(bt.h, t.h - FLOOR(GREATEST(EXTRACT(EPOCH FROM (now() - b.scanned)), 0) / 600)::INT)
                        - b.start_height)::INT AS lag,
                    (CASE WHEN bt.h IS NULL
                          THEN 6 + FLOOR(GREATEST(EXTRACT(EPOCH FROM (now() - b.scanned)), 0) / 4800)
                          ELSE 3 END)::INT AS tol
            ) a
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
                "measured": row.measured,
                "synced": row.synced,
                "synced_pct": share_pct(row.synced, row.measured),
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

    /// Conteos extra que /api/v2/features añade al payload de
    /// /api/stats/health sin duplicar su SQL: nodos entrantes con el flag
    /// NETWORK_LIMITED (misma definición que network_snapshots) y nodos
    /// entrantes que anunciaron `relay = false` (solo bloques; `NULL` es
    /// desconocido y no cuenta). Devuelve `(network_limited, relay_false)`.
    pub async fn get_feature_extra_counts(&self) -> Result<(i64, i64)> {
        let counts = sqlx::query(
            r#"
            SELECT
                COUNT(*) FILTER (WHERE b.services ~ 'NETWORK_LIMITED\||NETWORK_LIMITED\)') AS network_limited,
                COUNT(*) FILTER (WHERE b.relay = FALSE) AS relay_false
            FROM bnetwork b
            WHERE b.incoming = TRUE
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al obtener los conteos extra de /api/v2/features")?;

        let network_limited: i64 = counts
            .try_get("network_limited")
            .context("Fallo al leer 'network_limited' de los conteos extra")?;
        let relay_false: i64 = counts
            .try_get("relay_false")
            .context("Fallo al leer 'relay_false' de los conteos extra")?;

        Ok((network_limited, relay_false))
    }
    /// Nodos recientes para /api/nodes. Con `before` (cursor de paginación
    /// estable) devuelve los nodos escaneados antes de ese timestamp sin
    /// OFFSET; sin él, mantiene el comportamiento clásico por página.
    pub async fn get_recent_nodes(
        &self,
        limit: i64,
        offset: i64,
        before: Option<chrono::DateTime<Utc>>,
    ) -> Result<Vec<NodeInfo>> {
        // Consulta en tiempo de ejecución: el SQL cambia según el modo.
        // `address ASC` como desempate garantiza un orden total estable.
        let records = match before {
            Some(before) => sqlx::query(
                "SELECT address, soft, country, city, isp, detected, added, incoming, scanned
                FROM bnetwork
                WHERE scanned IS NOT NULL AND scanned < $1
                ORDER BY scanned DESC, address ASC
                LIMIT $2",
            )
            .bind(before)
            .bind(limit)
            .fetch_all(&self.0)
            .await,
            None => sqlx::query(
                "SELECT address, soft, country, city, isp, detected, added, incoming, scanned
                FROM bnetwork
                WHERE scanned IS NOT NULL
                ORDER BY scanned DESC, address ASC
                LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.0)
            .await,
        }
        .context("Fallo al obtener nodos recientes")?;

        let nodes = records
            .into_iter()
            .map(|r| NodeInfo {
                address: r.get("address"),
                soft: r.get("soft"),
                country: r.get("country"),
                city: r.get("city"),
                isp: r.get("isp"),
                detected: r.get("detected"),
                added: r.get("added"),
                incoming: r.get("incoming"),
                scanned: r.get("scanned"),
            })
            .collect();

        Ok(nodes)
    }
    /// Último contacto entrante de una IP (de `inbound_peers`, 90 días):
    /// cuándo se conectó a Crawly, con qué software y si escuchaba. `None` si
    /// no es una IP o nunca se conectó.
    pub async fn find_last_inbound(&self, address: &str) -> Result<Option<serde_json::Value>> {
        let ip: std::net::IpAddr = match address.parse() {
            Ok(ip) => ip,
            Err(_) => return Ok(None),
        };
        if ip.is_loopback() {
            return Ok(None);
        }
        let row = sqlx::query(
            r#"
            SELECT MAX(last_seen) AS last_seen, MIN(first_seen) AS first_seen,
                (ARRAY_AGG(soft ORDER BY last_seen DESC))[1] AS soft,
                (ARRAY_AGG(start_height ORDER BY last_seen DESC))[1] AS start_height,
                (ARRAY_AGG(reachable ORDER BY last_seen DESC))[1] AS reachable,
                COALESCE(SUM(connections), 0)::BIGINT AS connections,
                COUNT(DISTINCT day) AS days
            FROM inbound_peers
            WHERE ip = $1
            HAVING COUNT(*) > 0
            "#,
        )
        .bind(ip.to_string())
        .fetch_optional(&self.0)
        .await
        .context("Fallo al buscar el último contacto entrante")?;
        let Some(row) = row else { return Ok(None) };
        let last_seen: Option<chrono::DateTime<Utc>> = row.try_get("last_seen")?;
        let first_seen: Option<chrono::DateTime<Utc>> = row.try_get("first_seen")?;
        let soft: Option<String> = row.try_get("soft")?;
        let start_height: Option<i32> = row.try_get("start_height")?;
        let reachable: Option<bool> = row.try_get("reachable")?;
        let connections: i64 = row.try_get("connections")?;
        let days: i64 = row.try_get("days")?;
        Ok(Some(serde_json::json!({
            "last_seen": last_seen,
            "first_seen": first_seen,
            "soft": soft,
            "start_height": start_height,
            "reachable": reachable,
            "connections": connections,
            "days": days
        })))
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

        let node_info_result =
            sqlx::query_as::<_, (Option<String>, Option<i32>)>(
                "SELECT type, consecutive_failures FROM bnetwork WHERE address = $1",
            )
            .bind(&address_str)
            .fetch_optional(&self.0)
            .await;

        let node_info: Option<(Option<String>, Option<i32>)> = match node_info_result {
            Ok(info) => info,
            Err(e) => {
                tracing::error!("Failed to fetch node info for {}: {}", address_str, e);
                return Err(e.into());
            }
        };

        let node_type: Option<String> = node_info.as_ref().and_then(|(t, _)| t.clone());
        // Fallos consecutivos previos: si eran >= 2, este éxito es una
        // recuperación y se registra como evento 'up'.
        let previous_failures: i32 = node_info
            .and_then(|(_, failures)| failures)
            .unwrap_or(0);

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

        if previous_failures >= 2 {
            // Evento 'up' (recuperación tras >= 2 fallos consecutivos):
            // detail = segundos desde el último evento 'down' de esta
            // dirección (NULL si no existe). Un fallo de inserción no hace
            // fallar la recolección: se registra en debug y se continúa.
            if let Err(e) = sqlx::query(
                r#"
                INSERT INTO address_events (address, kind, detail)
                SELECT $1, 'up',
                    CASE WHEN d.down_at IS NULL THEN NULL
                         ELSE ((EXTRACT(EPOCH FROM ($2::timestamptz - d.down_at)))::bigint)::text
                    END
                FROM (
                    SELECT MAX(at) AS down_at
                    FROM address_events
                    WHERE address = $1 AND kind = 'down'
                ) d
                "#,
            )
            .bind(&address_str)
            .bind(now)
            .execute(&self.0)
            .await
            {
                tracing::debug!(
                    "No se pudo registrar el evento 'up' para {}: {}",
                    address_str,
                    e
                );
            }
        }

        Ok(())
    }

    /// Fallo durante un corte de red de Crawly (p. ej. Tor caído en el
    /// servidor): no se cuenta como fallo del nodo ni se poda; solo se
    /// aplaza el siguiente intento 30-90 min para no reintentar sin parar.
    pub async fn postpone_attempt(&self, address_with_port: &str) -> Result<()> {
        let address_part = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let address = address_part.trim_matches(|c| c == '[' || c == ']');
        let minutes: i64 = {
            let mut rng = rand::rng();
            rng.random_range(30..=90)
        };
        sqlx::query("UPDATE bnetwork SET next_attempt_time = now() + make_interval(mins => $1::int) WHERE address = $2")
            .bind(minutes as i32)
            .bind(address)
            .execute(&self.0)
            .await
            .context(format!("Fallo al aplazar el intento de {}", address))?;
        Ok(())
    }

    /// Abre un hueco de datos para `network` si no hay uno abierto.
    pub async fn open_data_gap(&self, network: &str, reason: &str) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO data_gaps (network, started_at, reason)
            SELECT $1, now(), $2
            WHERE NOT EXISTS (SELECT 1 FROM data_gaps WHERE network = $1 AND ended_at IS NULL)
            "#,
        )
        .bind(network)
        .bind(reason)
        .execute(&self.0)
        .await
        .context("Fallo al abrir el hueco de datos")?;
        Ok(())
    }

    /// Cierra el hueco abierto de `network`, si lo hay.
    pub async fn close_data_gap(&self, network: &str) -> Result<()> {
        sqlx::query("UPDATE data_gaps SET ended_at = now() WHERE network = $1 AND ended_at IS NULL")
            .bind(network)
            .execute(&self.0)
            .await
            .context("Fallo al cerrar el hueco de datos")?;
        Ok(())
    }

    /// Huecos de datos que se solapan con [since, ahora]: (red, inicio, fin, motivo).
    pub async fn get_data_gaps(
        &self,
        since: chrono::DateTime<Utc>,
    ) -> Result<Vec<(String, chrono::DateTime<Utc>, Option<chrono::DateTime<Utc>>, Option<String>)>> {
        let rows = sqlx::query_as::<_, (String, chrono::DateTime<Utc>, Option<chrono::DateTime<Utc>>, Option<String>)>(
            "SELECT network, started_at, ended_at, reason FROM data_gaps
             WHERE (ended_at IS NULL OR ended_at >= $1)
               AND (ended_at IS NULL OR ended_at - started_at >= interval '10 minutes')
             ORDER BY started_at",
        )
        .bind(since)
        .fetch_all(&self.0)
        .await
        .context("Fallo al leer los huecos de datos")?;
        Ok(rows)
    }

    pub async fn handle_failed_connection(&self, address_with_port: &str) -> Result<()> {
        let address_part = if let Some((host, _port)) = address_with_port.rsplit_once(':') {
            host
        } else {
            address_with_port
        };
        let address = address_part.trim_matches(|c| c == '[' || c == ']');

        // `incoming` y `scanned` se leen antes del UPDATE para emitir el
        // evento 'down': la alcanzabilidad previa al fallo y la hora del
        // primer fallo (scanned se sobrescribe con cada intento).
        let node_info: Option<(String, i32, Option<bool>, Option<chrono::DateTime<Utc>>)> =
            sqlx::query_as(
                "SELECT type, consecutive_failures, incoming, scanned FROM bnetwork WHERE address = $1",
            )
            .bind(address)
            .fetch_optional(&self.0)
            .await?;

        let (node_type, current_failures, was_incoming, last_success) =
            if let Some((fetched_type, fetched_failures, fetched_incoming, fetched_scanned)) =
                node_info
            {
                (
                    fetched_type,
                    fetched_failures,
                    fetched_incoming,
                    fetched_scanned,
                )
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

        // Evento 'down': segundo fallo consecutivo (de 1 a 2) de una
        // dirección que era alcanzable, para ignorar avisps puntuales.
        // detail = hora del primer fallo en ISO; un fallo de
        // inserción no hace fallar la recolección (debug y se continúa).
        if current_failures == 1 && was_incoming == Some(true) {
            let detail = last_success.map(|scanned| scanned.to_rfc3339());
            if let Err(e) = sqlx::query(
                "INSERT INTO address_events (address, kind, detail) VALUES ($1, 'down', $2)",
            )
            .bind(address)
            .bind(detail)
            .execute(&self.0)
            .await
            {
                tracing::debug!(
                    "No se pudo registrar el evento 'down' para {}: {}",
                    address,
                    e
                );
            }
        }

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

    /// Construye el payload JSON de un snapshot horario de la red a partir de
    /// unas pocas consultas GROUP BY sobre `bnetwork`. Con la tabla vacía
    /// devuelve ceros y objetos vacíos, nunca un error.
    pub async fn get_network_snapshot_data(&self) -> Result<serde_json::Value> {
        // Conteos generales, redes, servicios y sincronización en una pasada.
        // tip_height usa el mismo percentil 0.9 que /api/stats/health.
        let counts = sqlx::query(
            r#"
            WITH tip AS (
                -- Punta de la cadena: percentil 0.9 de la altura que dieron los
                -- nodos visitados en las últimas 2 h (si no hay, de todos).
                SELECT COALESCE(
                    (SELECT percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height)
                     FROM bnetwork
                     WHERE incoming = TRUE AND start_height > 0
                       AND scanned >= now() - INTERVAL '2 hours'),
                    (SELECT percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height)
                     FROM bnetwork
                     WHERE incoming = TRUE AND start_height > 0)
                ) AS h
            ), bucket_tip AS MATERIALIZED (
                -- Punta en cada tramo de 10 min: percentil 0.9 de la altura que
                -- dieron los nodos visitados con éxito en ese tramo. Así no se
                -- supone un bloque cada 600 s (los bloques a veces van lentos).
                SELECT date_bin('10 minutes', scanned, TIMESTAMPTZ '2000-01-01') AS bucket,
                       percentile_disc(0.9) WITHIN GROUP (ORDER BY start_height) AS h,
                       COUNT(*) AS n
                FROM bnetwork
                WHERE incoming = TRUE AND start_height > 0 AND consecutive_failures = 0
                GROUP BY 1
            )
            SELECT
                COUNT(*) FILTER (WHERE b.incoming = TRUE) AS reachable,
                COUNT(*) AS total_known,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type = 'ipv4') AS ipv4_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type = 'ipv6') AS ipv6_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type IN ('onionv2', 'onionv3')) AS onion_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type = 'i2p') AS i2p_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type = 'cjdns') AS cjdns_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.type = 'yggdrasil') AS yggdrasil_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ '(NETWORK\||NETWORK\))') AS archive_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE
                                 AND b.services ~ 'NETWORK_LIMITED\||NETWORK_LIMITED\)'
                                 AND b.services !~ '(NETWORK\||NETWORK\))') AS pruned_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ '(WITNESS\||WITNESS\))') AS witness_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ '(COMPACT_FILTERS\||COMPACT_FILTERS\))') AS compact_filters_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ '(BLOOM\||BLOOM\))') AS bloom_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ '(P2P_V2\||P2P_V2\))') AS p2p_v2_nodes,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.services ~ 'NETWORK_LIMITED\||NETWORK_LIMITED\)') AS network_limited_nodes,
                MAX(t.h) AS tip_height,
                COUNT(*) FILTER (WHERE b.incoming = TRUE AND b.start_height > 0
                                 AND b.consecutive_failures = 0
                                 AND a.lag BETWEEN -a.tol AND a.tol) AS synced_nodes
            FROM bnetwork b
            CROSS JOIN tip t
            LEFT JOIN bucket_tip bt
                ON bt.bucket = date_bin('10 minutes', b.scanned, TIMESTAMPTZ '2000-01-01')
               AND bt.n >= 20
            CROSS JOIN LATERAL (
                -- start_height es la altura en la última visita: se compara con
                -- la punta de ese mismo tramo de 10 min (tolerancia de 3 bloques).
                -- Si el tramo tiene pocos nodos, se estima como antes (~1 bloque
                -- cada 600 s, con tolerancia creciente).
                SELECT
                    (COALESCE(bt.h, t.h - FLOOR(GREATEST(EXTRACT(EPOCH FROM (now() - b.scanned)), 0) / 600)::INT)
                        - b.start_height)::INT AS lag,
                    (CASE WHEN bt.h IS NULL
                          THEN 6 + FLOOR(GREATEST(EXTRACT(EPOCH FROM (now() - b.scanned)), 0) / 4800)
                          ELSE 3 END)::INT AS tol
            ) a
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al construir el snapshot de la red (conteos)")?;

        let get_count = |name: &str| -> Result<i64> {
            counts
                .try_get::<i64, _>(name)
                .with_context(|| format!("Fallo al leer '{}' del snapshot de la red", name))
        };

        let tip_height: Option<i32> = counts
            .try_get("tip_height")
            .context("Fallo al leer 'tip_height' del snapshot de la red")?;

        // Países (solo clearnet) y ASN, top 60 de cada uno.
        let country_rows = sqlx::query(
            r#"
            SELECT country, COUNT(*) AS nodes
            FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
              AND country IS NOT NULL AND country <> ''
            GROUP BY country
            ORDER BY COUNT(*) DESC, country ASC
            LIMIT 60
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al construir el snapshot de la red (países)")?;

        let mut countries = serde_json::Map::new();
        for row in country_rows {
            let code: String = row
                .try_get("country")
                .context("Fallo al leer el país del snapshot de la red")?;
            let nodes: i64 = row
                .try_get("nodes")
                .context("Fallo al leer los nodos del snapshot de la red")?;
            countries.insert(code, serde_json::json!(nodes));
        }

        let asn_rows = sqlx::query(
            r#"
            SELECT asn, COUNT(*) AS nodes
            FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
              AND asn IS NOT NULL AND asn <> ''
            GROUP BY asn
            ORDER BY COUNT(*) DESC, asn ASC
            LIMIT 60
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al construir el snapshot de la red (ASN)")?;

        let mut asns = serde_json::Map::new();
        for row in asn_rows {
            let asn: String = row
                .try_get("asn")
                .context("Fallo al leer el ASN del snapshot de la red")?;
            let nodes: i64 = row
                .try_get("nodes")
                .context("Fallo al leer los nodos del snapshot de la red")?;
            asns.insert(asn, serde_json::json!(nodes));
        }

        // Clientes y versiones a partir de los user agents entrantes.
        let soft_rows = self.get_incoming_soft_counts().await?;
        let mut core_nodes: i64 = 0;
        let mut knots_nodes: i64 = 0;
        let mut other_nodes: i64 = 0;
        let mut version_counts: std::collections::BTreeMap<String, i64> =
            std::collections::BTreeMap::new();

        for (soft, count) in &soft_rows {
            let parsed = crate::common::parse_user_agent(soft.as_deref().unwrap_or(""));
            match parsed.client.as_str() {
                "Bitcoin Core" => core_nodes += count,
                "Bitcoin Knots" => knots_nodes += count,
                _ => other_nodes += count,
            }
            let key = if parsed.version.is_empty() {
                parsed.client.clone()
            } else {
                format!("{} {}", parsed.client, parsed.version)
            };
            *version_counts.entry(key).or_insert(0) += count;
        }

        let mut version_list: Vec<(String, i64)> = version_counts.into_iter().collect();
        version_list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut versions = serde_json::Map::new();
        for (key, count) in version_list.into_iter().take(30) {
            versions.insert(key, serde_json::json!(count));
        }

        Ok(serde_json::json!({
            "reachable": get_count("reachable")?,
            "total_known": get_count("total_known")?,
            "networks": {
                "ipv4": get_count("ipv4_nodes")?,
                "ipv6": get_count("ipv6_nodes")?,
                "onion": get_count("onion_nodes")?,
                "i2p": get_count("i2p_nodes")?,
                "cjdns": get_count("cjdns_nodes")?,
                "yggdrasil": get_count("yggdrasil_nodes")?
            },
            "archive": get_count("archive_nodes")?,
            "pruned": get_count("pruned_nodes")?,
            "clients": {
                "Bitcoin Core": core_nodes,
                "Bitcoin Knots": knots_nodes,
                "other": other_nodes
            },
            "versions": versions,
            "countries": countries,
            "asns": asns,
            "services": {
                "witness": get_count("witness_nodes")?,
                "compact_filters": get_count("compact_filters_nodes")?,
                "bloom": get_count("bloom_nodes")?,
                "p2p_v2": get_count("p2p_v2_nodes")?,
                "network_limited": get_count("network_limited_nodes")?
            },
            "tip_height": tip_height,
            "synced": get_count("synced_nodes")?
        }))
    }

    /// Snapshots de red desde `since` (inclusive), en orden ascendente de
    /// tiempo. Devuelve una lista vacía si aún no hay datos.
    pub async fn get_snapshots(
        &self,
        since: chrono::DateTime<Utc>,
    ) -> Result<Vec<(chrono::DateTime<Utc>, serde_json::Value)>> {
        let rows = sqlx::query(
            "SELECT snapshot_time, data FROM network_snapshots WHERE snapshot_time >= $1 ORDER BY snapshot_time ASC",
        )
        .bind(since)
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener los snapshots de red")?;

        Ok(rows
            .iter()
            .map(|row| {
                (
                    row.get::<chrono::DateTime<Utc>, _>("snapshot_time"),
                    row.get::<serde_json::Value, _>("data"),
                )
            })
            .collect())
    }

    /// Nodos alcanzables (`incoming = TRUE`) para el export CSV público,
    /// ordenados por dirección. Devuelve una lista vacía si aún no hay datos.
    pub async fn get_export_nodes(&self) -> Result<Vec<ExportNode>> {
        let rows = sqlx::query(
            r#"
            SELECT address, port, type, soft, protocol_version, services,
                   start_height, country, asn, isp, added, detected
            FROM bnetwork
            WHERE incoming = TRUE
            ORDER BY address
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener los nodos para el export CSV")?;

        Ok(rows
            .iter()
            .map(|row| ExportNode {
                address: row.get("address"),
                port: row.get("port"),
                node_type: row.get("type"),
                soft: row.get("soft"),
                protocol_version: row.get("protocol_version"),
                services: row.get("services"),
                start_height: row.get("start_height"),
                country: row.get("country"),
                asn: row.get("asn"),
                isp: row.get("isp"),
                added: row.get("added"),
                detected: row.get("detected"),
            })
            .collect())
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

        // Misma técnica que update_handshake_info: la CTE lee el soft
        // anterior en la misma sentencia para detectar el cambio de versión.
        let old_row = sqlx::query(
            r#"
            WITH old AS (
                SELECT soft FROM bnetwork WHERE address = $6 FOR UPDATE
            )
            UPDATE bnetwork
            SET
                soft = $1,
                services = $2,
                protocol_version = $3,
                start_height = $4,
                relay = $5
            WHERE address = $6
            RETURNING (SELECT soft FROM old) AS old_soft
            "#,
        )
        .bind(agent)
        .bind(services)
        .bind(protocol_version)
        .bind(start_height)
        .bind(relay)
        .bind(&address_str)
        .fetch_optional(&self.0)
        .await
        .context(format!(
            "Fallo al actualizar info (inbound) para {}",
            address_str
        ))?;

        let old_soft: Option<String> = old_row
            .as_ref()
            .and_then(|row| row.get::<Option<String>, _>("old_soft"));
        if let Some(old_soft) = old_soft {
            if !old_soft.is_empty() && old_soft != agent {
                self.record_soft_change_event(&address_str, &old_soft, agent)
                    .await;
            }
        }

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
        // Búsqueda por nombre de cliente (p. ej. "Bitcoin Core" o "Knots 29"):
        // se traduce a patrones ILIKE sobre el user agent crudo de `soft`.
        if let Some((include, exclude)) = crate::common::soft_search_patterns(query) {
            let records = sqlx::query(
                "SELECT address, soft, country, city, isp, detected, added, incoming
                FROM bnetwork
                WHERE soft ILIKE $1 AND ($2::text IS NULL OR soft NOT ILIKE $2)
                ORDER BY detected DESC NULLS LAST
                LIMIT 50",
            )
            .bind(&include)
            .bind(&exclude)
            .fetch_all(&self.0)
            .await
            .context("Fallo al buscar nodos")?;

            let nodes = records
                .iter()
                .map(|r| NodeInfo {
                    address: r.get("address"),
                    soft: r.get("soft"),
                    country: r.get("country"),
                    city: r.get("city"),
                    isp: r.get("isp"),
                    detected: r.get("detected"),
                    added: r.get("added"),
                    incoming: r.get("incoming"),
                    scanned: None,
                })
                .collect();

            return Ok(nodes);
        }

        // Texto del usuario literal en ILIKE: se escapan los comodines (\\, %, _).
        // La longitud la limita el manejador.
        let escaped = query
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{}%", escaped);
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
                scanned: None,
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

    /// Construye el payload JSON de /api/v2/decentralization. La base de
    /// países, ASN, Nakamoto e HHI son los nodos clearnet entrantes con país
    /// y ASN válidos; el ASN '0' se excluye porque se escribe cuando falla la
    /// búsqueda de ASN. `reachable` y `anonymous_share` cubren todos los
    /// nodos entrantes, incluido el tráfico onion/i2p. Con la tabla vacía
    /// devuelve ceros y listas vacías, nunca un error.
    pub async fn get_decentralization_stats(&self) -> Result<serde_json::Value> {
        // Conteos generales en una pasada.
        let counts = sqlx::query(
            r#"
            SELECT
                COUNT(*) FILTER (WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
                                 AND country IS NOT NULL AND country <> ''
                                 AND asn IS NOT NULL AND asn <> '' AND asn <> '0') AS geolocated,
                COUNT(*) FILTER (WHERE incoming = TRUE) AS reachable,
                COUNT(*) FILTER (WHERE incoming = TRUE
                                 AND type IN ('onionv2', 'onionv3', 'i2p', 'cjdns', 'yggdrasil')) AS anonymous
            FROM bnetwork
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al construir las estadísticas de descentralización (conteos)")?;

        let get_count = |name: &str| -> Result<i64> {
            counts
                .try_get::<i64, _>(name)
                .with_context(|| {
                    format!("Fallo al leer '{}' en las estadísticas de descentralización", name)
                })
        };
        let geolocated = get_count("geolocated")?;
        let reachable = get_count("reachable")?;
        let anonymous = get_count("anonymous")?;

        // Países de la base geolocalizada: todos, ordenados por nº de nodos.
        let country_rows = sqlx::query(
            r#"
            SELECT country, COUNT(*) AS nodes
            FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
              AND country IS NOT NULL AND country <> ''
              AND asn IS NOT NULL AND asn <> '' AND asn <> '0'
            GROUP BY country
            ORDER BY COUNT(*) DESC, country ASC
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al construir las estadísticas de descentralización (países)")?;

        let mut countries: Vec<(String, i64)> = Vec::new();
        for row in country_rows {
            let country: String = row
                .try_get("country")
                .context("Fallo al leer el país en las estadísticas de descentralización")?;
            let nodes: i64 = row
                .try_get("nodes")
                .context("Fallo al leer los nodos por país en las estadísticas de descentralización")?;
            countries.push((country, nodes));
        }

        // ASN con su ISP mayoritario (modo), para Nakamoto, HHI y el top 30.
        let asn_rows = sqlx::query(
            r#"
            WITH grouped AS (
                SELECT asn, COUNT(*) AS nodes
                FROM bnetwork
                WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
                  AND country IS NOT NULL AND country <> ''
                  AND asn IS NOT NULL AND asn <> '' AND asn <> '0'
                GROUP BY asn
            ),
            isp_ranked AS (
                SELECT asn, isp,
                    ROW_NUMBER() OVER (PARTITION BY asn ORDER BY COUNT(*) DESC, isp ASC) AS rn
                FROM bnetwork
                WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
                  AND country IS NOT NULL AND country <> ''
                  AND asn IS NOT NULL AND asn <> '' AND asn <> '0'
                GROUP BY asn, isp
            )
            SELECT g.asn, COALESCE(m.isp, '') AS isp, g.nodes
            FROM grouped g
            JOIN isp_ranked m ON g.asn = m.asn AND m.rn = 1
            ORDER BY g.nodes DESC, g.asn ASC
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al construir las estadísticas de descentralización (ASN)")?;

        let mut asns: Vec<(String, String, i64)> = Vec::new();
        for row in asn_rows {
            let asn: String = row
                .try_get("asn")
                .context("Fallo al leer el ASN en las estadísticas de descentralización")?;
            let isp: String = row
                .try_get("isp")
                .context("Fallo al leer el ISP en las estadísticas de descentralización")?;
            let nodes: i64 = row
                .try_get("nodes")
                .context("Fallo al leer los nodos por ASN en las estadísticas de descentralización")?;
            asns.push((asn, isp, nodes));
        }

        let country_counts: Vec<i64> = countries.iter().map(|(_, nodes)| *nodes).collect();
        let asn_counts: Vec<i64> = asns.iter().map(|(_, _, nodes)| *nodes).collect();

        let countries_json: Vec<serde_json::Value> = countries
            .iter()
            .map(|(country, nodes)| {
                serde_json::json!({
                    "country": country,
                    "nodes": nodes,
                    "share": share_pct(*nodes, geolocated)
                })
            })
            .collect();

        let providers_json: Vec<serde_json::Value> = asns
            .iter()
            .take(30)
            .map(|(asn, isp, nodes)| {
                serde_json::json!({
                    "asn": asn,
                    "isp": isp,
                    "nodes": nodes,
                    "share": share_pct(*nodes, geolocated),
                    "hosting": crate::common::is_hosting_asn(asn)
                })
            })
            .collect();

        let hosting_nodes: i64 = asns
            .iter()
            .filter(|(asn, _, _)| crate::common::is_hosting_asn(asn))
            .map(|(_, _, nodes)| *nodes)
            .sum();
        let hosting_share = share_pct(hosting_nodes, geolocated);
        let residential_share = ((100.0 - hosting_share) * 10.0).round() / 10.0;

        Ok(serde_json::json!({
            "geolocated": geolocated,
            "reachable": reachable,
            "anonymous_share": share_pct(anonymous, reachable),
            "countries": countries_json,
            "providers": providers_json,
            "nakamoto_country": crate::common::nakamoto_index(&country_counts, geolocated),
            "nakamoto_asn": crate::common::nakamoto_index(&asn_counts, geolocated),
            "hhi_asn": crate::common::hhi_index(&asn_counts, geolocated),
            "hosting_share": hosting_share,
            "residential_share": residential_share
        }))
    }

    /// Detecta clústeres sospechosos de Sybil (un mismo operador con muchos
    /// nodos) agrupando los nodos entrantes ipv4/ipv6 por prefijo de red
    /// (IPv4 /24, IPv6 /48), `soft` idéntico y servicios idénticos. Un grupo
    /// con 5 o más nodos se considera clúster. `estimated_operators` estima
    /// el nº de operadores reales: cada clúster de N nodos se cuenta como un
    /// solo operador. Devuelve ceros y listas vacías si aún no hay datos,
    /// nunca un error.
    pub async fn get_cluster_stats(&self) -> Result<serde_json::Value> {
        #[derive(Default)]
        struct ClusterGroup {
            nodes: i64,
            asns: HashMap<String, i64>,
            isps: HashMap<String, i64>,
            countries: HashMap<String, i64>,
        }

        const MIN_CLUSTER_NODES: i64 = 5;

        let rows = sqlx::query(
            r#"
            SELECT address, soft, services, asn, isp, country
            FROM bnetwork
            WHERE incoming = TRUE AND type IN ('ipv4', 'ipv6')
            "#,
        )
        .fetch_all(&self.0)
        .await
        .context("Fallo al obtener los nodos para detectar clústeres")?;

        let reachable = rows.len() as i64;

        // Clave del grupo: (prefijo de red, soft, flags de servicio ordenados
        // y unidos por comas). Los nombres de flags nunca contienen comas.
        let mut groups: HashMap<(String, Option<String>, String), ClusterGroup> =
            HashMap::new();

        for row in rows {
            let address: String = row
                .try_get("address")
                .context("Fallo al leer la dirección del nodo")?;
            let Some(prefix) = cluster_key(&address) else {
                continue;
            };
            let soft: Option<String> = row
                .try_get("soft")
                .context("Fallo al leer el soft del nodo")?;
            let services: Option<String> = row
                .try_get("services")
                .context("Fallo al leer los servicios del nodo")?;
            let mut flags = parse_service_flags(services.as_deref());
            flags.sort();

            let entry = groups
                .entry((prefix, soft, flags.join(",")))
                .or_default();
            entry.nodes += 1;

            let asn: Option<String> = row
                .try_get("asn")
                .context("Fallo al leer el ASN del nodo")?;
            if let Some(asn) = asn.filter(|value| !value.is_empty()) {
                *entry.asns.entry(asn).or_insert(0) += 1;
            }
            let isp: Option<String> = row
                .try_get("isp")
                .context("Fallo al leer el ISP del nodo")?;
            if let Some(isp) = isp.filter(|value| !value.is_empty()) {
                *entry.isps.entry(isp).or_insert(0) += 1;
            }
            let country: Option<String> = row
                .try_get("country")
                .context("Fallo al leer el país del nodo")?;
            if let Some(country) = country.filter(|value| !value.is_empty()) {
                *entry.countries.entry(country).or_insert(0) += 1;
            }
        }

        // Clústeres: grupos de 5 o más nodos, ordenados por nº de nodos
        // (desc) y, en caso de empate, por prefijo (asc).
        let mut clusters: Vec<(String, Option<String>, String, i64, ClusterGroup)> = groups
            .into_iter()
            .filter(|(_, group)| group.nodes >= MIN_CLUSTER_NODES)
            .map(|((prefix, soft, flags_key), group)| {
                (prefix, soft, flags_key, group.nodes, group)
            })
            .collect();

        clusters.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));

        let cluster_count = clusters.len() as i64;
        let nodes_in_clusters: i64 = clusters.iter().map(|c| c.3).sum();
        let collapsed_nodes: i64 = clusters.iter().map(|c| c.3 - 1).sum();
        let estimated_operators = (reachable - collapsed_nodes).max(0);

        let clusters_json: Vec<serde_json::Value> = clusters
            .iter()
            .take(50)
            .map(|(prefix, soft, flags_key, nodes, group)| {
                let services: Vec<String> = if flags_key.is_empty() {
                    Vec::new()
                } else {
                    flags_key.split(',').map(|flag| flag.to_string()).collect()
                };
                serde_json::json!({
                    "prefix": prefix,
                    "soft": soft,
                    "services": services,
                    "nodes": nodes,
                    "asn": most_common(&group.asns),
                    "isp": most_common(&group.isps),
                    "country": most_common(&group.countries)
                })
            })
            .collect();

        Ok(serde_json::json!({
            "clusters": clusters_json,
            "nodes_in_clusters": nodes_in_clusters,
            "cluster_count": cluster_count,
            "reachable": reachable,
            "estimated_operators": estimated_operators
        }))
    }

    /// Alcanzables (`reachable`) del snapshot de `network_snapshots` más
    /// cercano a `target`, siempre que haya alguno dentro de ±3 horas.
    /// Devuelve `None` si no hay ningún snapshot en esa ventana.
    pub async fn get_closest_snapshot_reachable(
        &self,
        target: chrono::DateTime<Utc>,
    ) -> Result<Option<i64>> {
        let row = sqlx::query(
            r#"
            SELECT data->>'reachable' AS reachable
            FROM network_snapshots
            WHERE snapshot_time BETWEEN $1 - INTERVAL '3 hours' AND $1 + INTERVAL '3 hours'
            ORDER BY ABS(EXTRACT(EPOCH FROM (snapshot_time - $1)))
            LIMIT 1
            "#,
        )
        .bind(target)
        .fetch_optional(&self.0)
        .await
        .context("Fallo al buscar el snapshot más cercano en el tiempo")?;

        let Some(row) = row else {
            return Ok(None);
        };
        let raw: Option<String> = row
            .try_get("reachable")
            .context("Fallo al leer 'reachable' del snapshot más cercano")?;
        Ok(raw.and_then(|value| value.parse::<i64>().ok()))
    }

    /// Churn de las últimas 24-48 horas: `joined` cuenta los nodos añadidos
    /// hace menos de 48 horas con algún éxito hoy o ayer cuyo primer día con
    /// éxitos en `node_daily` es desde ayer; `left` cuenta los nodos que
    /// tenían éxitos hace dos días pero ninguno ayer ni hoy (sin exigir
    /// `incoming`, que pasa a FALSE tras 3 fallos y dejaba `left` siempre a 0).
    pub async fn get_churn_24h(&self) -> Result<(i64, i64)> {
        let joined: i64 = sqlx::query_scalar(
            r#"
            WITH recent_ok AS (
                SELECT DISTINCT address
                FROM node_daily
                WHERE ok > 0 AND day >= (now() AT TIME ZONE 'UTC')::date - 1
            )
            SELECT COUNT(*)::bigint
            FROM recent_ok r
            JOIN bnetwork b ON b.address = r.address
            WHERE b.added >= now() - INTERVAL '48 hours'
              AND NOT EXISTS (
                  SELECT 1
                  FROM node_daily nd
                  WHERE nd.address = r.address AND nd.ok > 0
                    AND nd.day < (now() AT TIME ZONE 'UTC')::date - 1
              )
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al calcular las altas del churn de 24h")?;

        let left: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)::bigint
            FROM node_daily nd
            WHERE nd.day = (now() AT TIME ZONE 'UTC')::date - 2
              AND nd.ok > 0
              AND NOT EXISTS (
                  SELECT 1
                  FROM node_daily x
                  WHERE x.address = nd.address
                    AND x.day >= (now() AT TIME ZONE 'UTC')::date - 1
                    AND x.ok > 0
              )
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al calcular las bajas del churn de 24h")?;

        Ok((joined, left))
    }

    /// Construye el payload de `/api/v2/summary` sin `tip_height` ni
    /// `updated_at` (los añade el llamador): conteos actuales de la red,
    /// cambio de alcanzabilidad respecto al snapshot más cercano de cada
    /// periodo (±3 h; `null` si no hay snapshot) y churn de 24 h (`null` si
    /// su cálculo falla). Con las tablas vacías devuelve ceros y nulos.
    pub async fn get_summary_payload(&self) -> Result<serde_json::Value> {
        let counts = sqlx::query(
            r#"
            SELECT
                COUNT(*) FILTER (WHERE incoming = TRUE) AS reachable,
                COUNT(*) AS total_known,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type = 'ipv4') AS ipv4_nodes,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type = 'ipv6') AS ipv6_nodes,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type IN ('onionv2', 'onionv3')) AS onion_nodes,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type = 'i2p') AS i2p_nodes,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type = 'cjdns') AS cjdns_nodes,
                COUNT(*) FILTER (WHERE incoming = TRUE AND type = 'yggdrasil') AS yggdrasil_nodes
            FROM bnetwork
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al construir el resumen de la red (conteos)")?;

        let get_count = |name: &str| -> Result<i64> {
            counts
                .try_get::<i64, _>(name)
                .with_context(|| format!("Fallo al leer '{}' en el resumen de la red", name))
        };

        let reachable = get_count("reachable")?;
        let total_known = get_count("total_known")?;

        let networks = serde_json::json!({
            "ipv4": get_count("ipv4_nodes")?,
            "ipv6": get_count("ipv6_nodes")?,
            "onion": get_count("onion_nodes")?,
            "i2p": get_count("i2p_nodes")?,
            "cjdns": get_count("cjdns_nodes")?,
            "yggdrasil": get_count("yggdrasil_nodes")?
        });

        // Cambio de alcanzabilidad: alcanzable ahora menos el alcanzable en
        // el snapshot más cercano a (now - periodo), dentro de ±3 h.
        let now = Utc::now();
        let mut change = serde_json::Map::new();
        for (key, hours) in [("24h", 24i64), ("7d", 7 * 24), ("30d", 30 * 24)] {
            let target = now - chrono::Duration::hours(hours);
            let delta = match self.get_closest_snapshot_reachable(target).await {
                Ok(Some(past_reachable)) => Some(reachable - past_reachable),
                Ok(None) => None,
                Err(e) => {
                    tracing::warn!(
                        "[Summary] Fallo al buscar el snapshot de {}: {:?}",
                        key,
                        e
                    );
                    None
                }
            };
            change.insert(
                key.to_string(),
                match delta {
                    Some(delta) => serde_json::json!(delta),
                    None => serde_json::Value::Null,
                },
            );
        }

        let churn_24h = match self.get_churn_24h().await {
            Ok((joined, left)) => serde_json::json!({ "joined": joined, "left": left }),
            Err(e) => {
                tracing::warn!("[Summary] Fallo al calcular el churn de 24h: {:?}", e);
                serde_json::Value::Null
            }
        };

        Ok(serde_json::json!({
            "reachable": reachable,
            "total_known": total_known,
            "networks": networks,
            "change": change,
            "churn_24h": churn_24h
        }))
    }

    /// Payload de `/api/v2/nonlistening`: estimación de la población de nodos
    /// que no escuchan, derivada de los pares entrantes de `inbound_peers`.
    /// La ventana es el último día UTC completo (`window_end` es su medianoche
    /// UTC) y `history` cubre ese día más los 6 anteriores (más antiguo
    /// primero). Con las tablas vacías devuelve ceros.
    pub async fn get_nonlistening_stats(&self) -> Result<serde_json::Value> {
        let window_day = Utc::now().date_naive() - chrono::Duration::days(1);
        let history_start = window_day - chrono::Duration::days(6);

        // Por día: bandas no escuchantes de clearnet (mismo par, mismo
        // software y altura redondeada a 144 bloques = un nodo tras un NAT),
        // bandas aún sin comprobar y pares alcanzables distintos (la muestra
        // que calibra la estimación).
        let rows = sqlx::query(
            r#"
            WITH bands AS (
                SELECT day,
                    BOOL_OR(net IN ('ipv4', 'ipv6') AND reachable = FALSE AND crawler = FALSE) AS is_clearnet,
                    BOOL_OR(net IN ('ipv4', 'ipv6') AND reachable IS NULL AND crawler = FALSE) AS is_unknown
                FROM inbound_peers
                WHERE day BETWEEN $1 AND $2 AND vantage = 'main'
                GROUP BY day, ip, soft, (start_height / 144) * 144
            ),
            per_band AS (
                SELECT day,
                    COUNT(*) FILTER (WHERE is_clearnet) AS seen_clearnet,
                    COUNT(*) FILTER (WHERE is_unknown) AS seen_unknown
                FROM bands GROUP BY day
            ),
            per_peer AS (
                SELECT day,
                    COUNT(DISTINCT ip) FILTER (
                        WHERE net IN ('ipv4', 'ipv6') AND reachable = TRUE AND crawler = FALSE
                    ) AS seen_reachable,
                    COUNT(DISTINCT ip) FILTER (WHERE crawler = TRUE) AS crawlers,
                    COALESCE(SUM(connections) FILTER (WHERE net = 'local'), 0)::BIGINT AS tor_i2p_connections
                FROM inbound_peers
                WHERE day BETWEEN $1 AND $2 AND vantage = 'main'
                GROUP BY day
            )
            SELECT p.day,
                COALESCE(b.seen_clearnet, 0) AS seen_clearnet,
                COALESCE(b.seen_unknown, 0) AS seen_unknown,
                p.seen_reachable, p.crawlers, p.tor_i2p_connections
            FROM per_peer p LEFT JOIN per_band b ON b.day = p.day
            "#,
        )
        .bind(history_start)
        .bind(window_day)
        .fetch_all(&self.0)
        .await
        .context("Fallo al contar los pares entrantes por día")?;

        let mut per_day: HashMap<chrono::NaiveDate, DayCounts> = HashMap::new();
        for row in rows {
            let day: chrono::NaiveDate = row.try_get("day").context("day")?;
            per_day.insert(
                day,
                DayCounts {
                    seen_clearnet: row.try_get("seen_clearnet").context("seen_clearnet")?,
                    seen_unknown: row.try_get("seen_unknown").context("seen_unknown")?,
                    seen_reachable: row.try_get("seen_reachable").context("seen_reachable")?,
                    crawlers: row.try_get("crawlers").context("crawlers")?,
                    tor_i2p_connections: row
                        .try_get("tor_i2p_connections")
                        .context("tor_i2p_connections")?,
                },
            );
        }

        // Nodos alcanzables: total (como /api/v2/summary) y solo IPv4/IPv6,
        // que es la población con la que se compara la muestra de clearnet.
        let reach = sqlx::query(
            r#"
            SELECT COUNT(*) AS reachable_nodes,
                COUNT(*) FILTER (WHERE type IN ('ipv4', 'ipv6')) AS reachable_clearnet
            FROM bnetwork WHERE incoming = TRUE
            "#,
        )
        .fetch_one(&self.0)
        .await
        .context("Fallo al contar los nodos alcanzables")?;
        let reachable_nodes: i64 = reach.try_get("reachable_nodes").context("reachable_nodes")?;
        let reachable_clearnet: i64 = reach
            .try_get("reachable_clearnet")
            .context("reachable_clearnet")?;

        let today = per_day.get(&window_day).cloned().unwrap_or_default();
        let daily: Vec<DayCounts> = per_day.values().cloned().collect();
        let estimate = estimate_nonlistening(&today, &daily, reachable_clearnet);

        let window_end = (window_day + chrono::Duration::days(1))
            .and_hms_opt(0, 0, 0)
            .expect("la medianoche UTC es una hora válida")
            .and_utc();

        Ok(serde_json::json!({
            "window_end": window_end.to_rfc3339(),
            "seen_clearnet": today.seen_clearnet,
            "seen_unknown": today.seen_unknown,
            "seen_reachable": today.seen_reachable,
            "crawlers": today.crawlers,
            "tor_i2p_connections": today.tor_i2p_connections,
            "reachable_nodes": reachable_nodes,
            "reachable_clearnet": reachable_clearnet,
            "estimate": estimate.map(|(low, mid, high)| serde_json::json!({
                "low": low, "mid": mid, "high": high
            })),
            "history": nonlistening_history(window_day, &per_day),
            "method": NONLISTENING_METHOD
        }))
    }

    /// Dirección de donación actual: la de menor `idx` sin usar; `None` si
    /// la tabla está vacía o todas están usadas.
    pub async fn current_donation_address(&self) -> Result<Option<(i32, String)>> {
        let row = sqlx::query_as::<_, (i32, String)>(
            "SELECT idx, address FROM donation_addresses
             WHERE used_at IS NULL ORDER BY idx LIMIT 1",
        )
        .fetch_optional(&self.0)
        .await
        .context("Fallo al leer la dirección de donación actual")?;
        Ok(row)
    }

    /// Guarda la dirección de donación del índice `idx`; no hace nada si
    /// ese índice ya existe.
    pub async fn insert_donation_address(&self, idx: i32, address: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO donation_addresses (idx, address)
             VALUES ($1, $2) ON CONFLICT (idx) DO NOTHING",
        )
        .bind(idx)
        .bind(address)
        .execute(&self.0)
        .await
        .context("Fallo al insertar la dirección de donación")?;
        Ok(())
    }

    /// Marca la dirección del índice `idx` como usada por la transacción
    /// `txid` (si se conoce); `used_at` solo se pone si estaba NULL.
    pub async fn mark_donation_used(&self, idx: i32, txid: Option<&str>) -> Result<()> {
        sqlx::query(
            "UPDATE donation_addresses
             SET used_at = now(), first_txid = $2
             WHERE idx = $1 AND used_at IS NULL",
        )
        .bind(idx)
        .bind(txid)
        .execute(&self.0)
        .await
        .context("Fallo al marcar la dirección de donación como usada")?;
        Ok(())
    }
}

/// Contadores de un día de `inbound_peers`.
#[derive(Clone, Default, Debug, PartialEq)]
struct DayCounts {
    seen_clearnet: i64,
    seen_unknown: i64,
    seen_reachable: i64,
    crawlers: i64,
    tor_i2p_connections: i64,
}

/// Mínimo de pares alcanzables distintos en un día para que la calibración
/// tenga sentido; por debajo no se publica estimación (solo lo observado).
const MIN_REACHABLE_SAMPLE: i64 = 30;
/// Margen de incertidumbre que se añade a la horquilla de los días medidos.
const MARGIN_LOW: f64 = 0.8;
const MARGIN_HIGH: f64 = 1.25;

/// Explicación breve del método, incluida en el payload de
/// `/api/v2/nonlistening` y mostrada en la app (en inglés, como la app).
const NONLISTENING_METHOD: &str = "Crawly also listens for incoming connections. Every peer that connects is checked: if Crawly can connect back to it, it is a listening node; if not, it is a node that doesn't accept connections. Peers with the same IP, software and block height are counted as one node; crawlers are left out. Listening and non-listening nodes run the same software, so they connect out at the same rate: the share of all listening nodes that reached Crawly in a day tells how likely any node is to reach it, and the non-listening count is scaled by that share. The range covers the last 7 days plus a margin. Their IPs are never published; you can only look up your own address.";

/// Estimación de la población de nodos que no escuchan.
///
/// Los nodos que escuchan y los que no ejecutan el mismo software y abren
/// conexiones salientes al mismo ritmo, así que la probabilidad de que un
/// nodo cualquiera conecte con Crawly en un día se mide con los que escuchan:
/// `p = seen_reachable / reachable_clearnet`. Entonces `N ≈ seen_clearnet / p`.
/// La horquilla es el mínimo y el máximo de esa estimación en los días con
/// muestra suficiente, con un margen, y nunca baja de lo observado hoy.
/// Devuelve `None` si hoy no hay muestra suficiente.
fn estimate_nonlistening(
    today: &DayCounts,
    daily: &[DayCounts],
    reachable_clearnet: i64,
) -> Option<(i64, i64, i64)> {
    let point = |d: &DayCounts| -> Option<f64> {
        if d.seen_reachable < MIN_REACHABLE_SAMPLE || reachable_clearnet <= 0 {
            return None;
        }
        Some(d.seen_clearnet as f64 * reachable_clearnet as f64 / d.seen_reachable as f64)
    };
    let mid = point(today)?;
    let points: Vec<f64> = daily.iter().filter_map(point).chain(std::iter::once(mid)).collect();
    let min = points.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = points.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let low = ((min * MARGIN_LOW).round() as i64).max(today.seen_clearnet);
    let high = ((max * MARGIN_HIGH).round() as i64).max(low);
    let mid = (mid.round() as i64).clamp(low, high);
    Some((low, mid, high))
}

/// Historial de 7 días (la ventana y los 6 anteriores, más antiguo primero)
/// con el `seen_clearnet` de cada día; los días sin datos valen cero.
fn nonlistening_history(
    window_day: chrono::NaiveDate,
    per_day: &HashMap<chrono::NaiveDate, DayCounts>,
) -> Vec<serde_json::Value> {
    (0..7)
        .map(|offset| {
            let day = window_day - chrono::Duration::days(6 - offset as i64);
            let c = per_day.get(&day).cloned().unwrap_or_default();
            serde_json::json!({
                "day": day.format("%Y-%m-%d").to_string(),
                "seen_clearnet": c.seen_clearnet,
                "seen_reachable": c.seen_reachable
            })
        })
        .collect()
}

/// Payload inicial de `/api/v2/nonlistening` (valor por defecto de la
/// caché): la forma completa con todos los contadores a cero.
pub fn zero_nonlistening_payload() -> serde_json::Value {
    let window_day = Utc::now().date_naive() - chrono::Duration::days(1);
    let window_end = (window_day + chrono::Duration::days(1))
        .and_hms_opt(0, 0, 0)
        .expect("la medianoche UTC es una hora válida")
        .and_utc();
    serde_json::json!({
        "window_end": window_end.to_rfc3339(),
        "seen_clearnet": 0,
        "seen_unknown": 0,
        "seen_reachable": 0,
        "crawlers": 0,
        "tor_i2p_connections": 0,
        "reachable_nodes": 0,
        "reachable_clearnet": 0,
        "estimate": null,
        "history": nonlistening_history(window_day, &HashMap::new()),
        "method": NONLISTENING_METHOD
    })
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

/// Detalle del evento 'soft' (cambio de user agent): el agent anterior y el
/// nuevo unidos por " -> " (p. ej. "/Satoshi:30.0.0/ -> /Satoshi:31.0.0/").
fn soft_change_detail(old_agent: &str, new_agent: &str) -> String {
    format!("{old_agent} -> {new_agent}")
}

#[cfg(test)]
mod tests {
    use super::{
        cluster_key, estimate_nonlistening, parse_service_flags, share_pct, soft_change_detail,
        uptime_pct, Database,
    };

    /// Clave del bloqueo advisory que serializa la creación de tablas de
    /// prueba entre las distintas pruebas del módulo.
    const TABLE_LOCK_KEY: i64 = 20261215;

    /// `CREATE TABLE IF NOT EXISTS` no es atómico: dos pruebas en paralelo que
    /// lo ejecuten a la vez pueden chocar en el catálogo de Postgres
    /// (pg_type_typname_nsp_index). El bloqueo advisory de transacción
    /// serializa la creación y se libera solo, aun si la prueba paniquea.
    async fn create_table_if_not_exists(db: &Database, ddl: &str, context: &str) {
        let mut tx = db.0.begin().await.expect(context);
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(TABLE_LOCK_KEY)
            .execute(&mut *tx)
            .await
            .expect(context);
        sqlx::query(ddl).execute(&mut *tx).await.expect(context);
        tx.commit().await.expect(context);
    }

    #[test]
    fn cluster_key_groups_ipv4_by_24() {
        assert_eq!(cluster_key("1.2.3.4"), Some("1.2.3.0/24".to_string()));
        assert_eq!(
            cluster_key("255.255.255.255"),
            Some("255.255.255.0/24".to_string())
        );
        // Mismo /24 => misma clave; /24 distinto => clave distinta.
        assert_eq!(cluster_key("1.2.3.4"), cluster_key("1.2.3.200"));
        assert_ne!(cluster_key("1.2.3.4"), cluster_key("1.2.4.4"));
    }

    #[test]
    fn cluster_key_handles_ipv6_compressed_forms() {
        // Las formas comprimida y expandida de la misma dirección producen
        // la misma clave: los tres primeros hextets expandidos.
        assert_eq!(
            cluster_key("2001:db8:1234::1"),
            Some("2001:db8:1234::/48".to_string())
        );
        assert_eq!(
            cluster_key("2001:0db8:1234:0000:0000:0000:0000:0001"),
            cluster_key("2001:db8:1234::1")
        );
        assert_eq!(
            cluster_key("2001:db8:0:1::"),
            Some("2001:db8:0::/48".to_string())
        );
        // Distintos /48 => claves distintas.
        assert_ne!(cluster_key("2001:db8:1234::1"), cluster_key("2001:db8:5678::1"));
    }

    #[test]
    fn cluster_key_rejects_invalid_addresses() {
        assert_eq!(cluster_key("no-es-una-ip"), None);
        assert_eq!(cluster_key(""), None);
        assert_eq!(cluster_key("1.2.3"), None);
        assert_eq!(cluster_key("1.2.3.4.5"), None);
        // Direcciones que no son IPv4/IPv6 (Tor, I2P, nombres).
        assert_eq!(cluster_key("example.onion"), None);
        assert_eq!(cluster_key("example.i2p"), None);
    }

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

    #[test]
    fn soft_change_detail_formats_old_arrow_new() {
        assert_eq!(
            soft_change_detail("/Satoshi:30.0.0/", "/Satoshi:31.0.0/"),
            "/Satoshi:30.0.0/ -> /Satoshi:31.0.0/"
        );
        // El formato no depende del contenido: cualquier par se une con " -> ".
        assert_eq!(soft_change_detail("old", "new"), "old -> new");
    }

    #[tokio::test]
    async fn node_uptime_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");
        create_table_if_not_exists(
            &db,
            "CREATE TABLE IF NOT EXISTS node_daily (address TEXT NOT NULL, day DATE NOT NULL, ok INTEGER NOT NULL DEFAULT 0, fail INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (address, day))",
            "tabla node_daily",
        )
        .await;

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

    #[tokio::test]
    async fn network_snapshots_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");
        create_table_if_not_exists(
            &db,
            "CREATE TABLE IF NOT EXISTS network_snapshots (snapshot_time TIMESTAMPTZ PRIMARY KEY, data JSONB NOT NULL)",
            "tabla network_snapshots",
        )
        .await;

        let addr_a = "smoke-test-node-37a";
        let addr_b = "smoke-test-node-37b";
        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-37%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM network_snapshots WHERE data ? 'smoke37'")
            .execute(&db.0)
            .await
            .unwrap();

        // Nodo clearnet entrante (ipv4, CON NETWORK por tanto archive, no
        // pruned) con user agent de Bitcoin Core.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, services, soft, start_height, country, asn)
             VALUES ($1, TRUE, 'ipv4', 'ServiceFlags(NETWORK|WITNESS|COMPACT_FILTERS|BLOOM|P2P_V2)', '/Satoshi:30.0.0/', 800000, 'ES', 'AS3237')",
        )
        .bind(addr_a)
        .execute(&db.0)
        .await
        .unwrap();
        // Nodo onion entrante, pruned (NETWORK_LIMITED sin NETWORK) y Knots.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, services, soft, start_height, country, asn)
             VALUES ($1, TRUE, 'onionv3', 'ServiceFlags(NETWORK_LIMITED)', '/Satoshi:28.1.0/Knots:20250305/', 800000, NULL, NULL)",
        )
        .bind(addr_b)
        .execute(&db.0)
        .await
        .unwrap();

        // Filas masivas para garantizar que el país/ASN de prueba entre en el
        // top 60 a pesar del LIMIT: se insertan más filas que el conteo
        // actual del puesto 60 de cada lista.
        let country_cutoff: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) AS c FROM bnetwork WHERE incoming AND type IN ('ipv4', 'ipv6') AND country IS NOT NULL AND country <> '' GROUP BY country ORDER BY c DESC OFFSET 59 LIMIT 1",
        )
        .fetch_optional(&db.0)
        .await
        .unwrap()
        .unwrap_or(0);
        let asn_cutoff: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) AS c FROM bnetwork WHERE incoming AND type IN ('ipv4', 'ipv6') AND asn IS NOT NULL AND asn <> '' GROUP BY asn ORDER BY c DESC OFFSET 59 LIMIT 1",
        )
        .fetch_optional(&db.0)
        .await
        .unwrap()
        .unwrap_or(0);
        let mass_rows = country_cutoff.max(asn_cutoff) + 1;
        for i in 0..mass_rows {
            sqlx::query(
                "INSERT INTO bnetwork (address, incoming, type, country, asn, start_height)
                 VALUES ($1, TRUE, 'ipv4', 'ZZ', 'AS999999', 0)",
            )
            .bind(format!("smoke-test-node-37m-{}", i))
            .execute(&db.0)
            .await
            .unwrap();
        }

        // La instantánea construida desde bnetwork tiene la forma completa.
        let data = db
            .get_network_snapshot_data()
            .await
            .expect("datos de la instantánea");
        let reachable = data["reachable"].as_i64().expect("reachable");
        let total_known = data["total_known"].as_i64().expect("total_known");
        assert!(total_known >= reachable);
        assert!(reachable >= 2); // los dos nodos de prueba

        let networks = data["networks"].as_object().expect("networks");
        for key in ["ipv4", "ipv6", "onion", "i2p", "cjdns", "yggdrasil"] {
            assert!(networks.contains_key(key), "networks falta {}", key);
        }
        assert!(networks["ipv4"].as_i64().unwrap() >= 1);
        assert!(networks["onion"].as_i64().unwrap() >= 1);

        assert!(data["archive"].as_i64().unwrap() >= 1); // addr_a tiene NETWORK
        assert!(data["pruned"].as_i64().unwrap() >= 1); // addr_b sin NETWORK

        let clients = data["clients"].as_object().expect("clients");
        assert!(clients["Bitcoin Core"].as_i64().unwrap() >= 1);
        assert!(clients["Bitcoin Knots"].as_i64().unwrap() >= 1);
        assert!(clients.contains_key("other"));

        let versions = data["versions"].as_object().expect("versions");
        assert!(versions.len() <= 30);
        assert!(versions["Bitcoin Core 30.0.0"].as_i64().unwrap() >= 1);
        assert!(versions["Bitcoin Knots 28.1.0"].as_i64().unwrap() >= 1);

        // Países y ASN: top 60, solo clearnet. Las filas masivas garantizan
        // que ZZ/AS999999 estén entre los primeros 60.
        let countries = data["countries"].as_object().expect("countries");
        assert!(countries.len() <= 60);
        assert!(countries.values().all(|v| v.as_i64().unwrap_or(0) >= 1));
        assert!(countries["ZZ"].as_i64().unwrap() >= 1);
        let asns = data["asns"].as_object().expect("asns");
        assert!(asns.len() <= 60);
        assert!(asns.values().all(|v| v.as_i64().unwrap_or(0) >= 1));
        assert!(asns["AS999999"].as_i64().unwrap() >= 1);

        let services = data["services"].as_object().expect("services");
        for key in [
            "witness",
            "compact_filters",
            "bloom",
            "p2p_v2",
            "network_limited",
        ] {
            assert!(services.contains_key(key), "services falta {}", key);
        }
        assert!(services["witness"].as_i64().unwrap() >= 1);
        assert!(services["network_limited"].as_i64().unwrap() >= 1);

        assert!(data.get("tip_height").is_some());
        assert!(data["synced"].as_i64().unwrap() >= 0);

        // get_snapshots: filtrado por fecha y orden ascendente.
        let now = chrono::Utc::now();
        let t1 = now - chrono::Duration::hours(3);
        let t2 = now - chrono::Duration::hours(2);
        let t3 = now - chrono::Duration::hours(1);
        for (i, t) in [t1, t2, t3].iter().copied().enumerate() {
            sqlx::query("INSERT INTO network_snapshots (snapshot_time, data) VALUES ($1, $2)")
                .bind(t)
                .bind(serde_json::json!({ "smoke37": i + 1 }))
                .execute(&db.0)
                .await
                .unwrap();
        }

        let all = db
            .get_snapshots(now - chrono::Duration::days(90))
            .await
            .expect("snapshots");
        let mine: Vec<&(chrono::DateTime<chrono::Utc>, serde_json::Value)> = all
            .iter()
            .filter(|(_, d)| d.get("smoke37").is_some())
            .collect();
        assert_eq!(mine.len(), 3);
        assert!(mine[0].0 < mine[1].0 && mine[1].0 < mine[2].0);
        assert_eq!(mine[0].1["smoke37"], serde_json::json!(1));
        assert_eq!(mine[2].1["smoke37"], serde_json::json!(3));

        let recent = db
            .get_snapshots(now - chrono::Duration::minutes(90))
            .await
            .expect("snapshots recientes");
        let mine_recent: Vec<_> = recent
            .iter()
            .filter(|(_, d)| d.get("smoke37").is_some())
            .collect();
        assert_eq!(mine_recent.len(), 1);
        assert_eq!(mine_recent[0].1["smoke37"], serde_json::json!(3));

        let future = db
            .get_snapshots(now + chrono::Duration::hours(1))
            .await
            .expect("snapshots futuros");
        assert!(future
            .iter()
            .all(|(_, d)| d.get("smoke37").is_none()));

        // Retención: de los antiguos solo sobrevive el primero de cada día UTC;
        // los de menos de 90 días se conservan todos.
        let today = chrono::Utc::now().date_naive();
        let d95 = today - chrono::Duration::days(95);
        let d94 = today - chrono::Duration::days(94);
        let d89 = today - chrono::Duration::days(89);

        // Los días antiguos de prueba se limpian antes de insertar los
        // fixtures para controlar el escenario: la retención real eliminaría
        // de todas formas todo salvo la primera fila de cada día.
        sqlx::query(
            "DELETE FROM network_snapshots
             WHERE (snapshot_time AT TIME ZONE 'UTC')::date = $1
                OR (snapshot_time AT TIME ZONE 'UTC')::date = $2",
        )
        .bind(d95)
        .bind(d94)
        .execute(&db.0)
        .await
        .unwrap();

        let t_a = d95.and_hms_opt(1, 0, 0).unwrap().and_utc();
        let t_b = d95.and_hms_opt(5, 0, 0).unwrap().and_utc();
        let t_c = d95.and_hms_opt(9, 0, 0).unwrap().and_utc();
        let t_d = d94.and_hms_opt(3, 0, 0).unwrap().and_utc();
        let t_e = d89.and_hms_opt(3, 0, 0).unwrap().and_utc();
        let t_f = d89.and_hms_opt(7, 0, 0).unwrap().and_utc();
        for t in [t_a, t_b, t_c, t_d, t_e, t_f] {
            sqlx::query("INSERT INTO network_snapshots (snapshot_time, data) VALUES ($1, $2)")
                .bind(t)
                .bind(serde_json::json!({ "smoke37": "retention" }))
                .execute(&db.0)
                .await
                .unwrap();
        }

        db.clean_network_snapshots()
            .await
            .expect("clean_network_snapshots");

        let retention_cases = [
            (t_a, 1i64), // primero de su día: se conserva
            (t_b, 0),    // no primero de su día: se borra
            (t_c, 0),
            (t_d, 1),    // primero de otro día antiguo: se conserva
            (t_e, 1),    // menos de 90 días: todo se conserva
            (t_f, 1),
        ];
        for (t, expected) in retention_cases {
            let count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM network_snapshots WHERE snapshot_time = $1",
            )
            .bind(t)
            .fetch_one(&db.0)
            .await
            .unwrap();
            assert_eq!(count, expected, "snapshot en {}", t);
        }

        // El backfill de la migración es idempotente y deja los datos de
        // hourly_stats con la marca 'backfilled'.
        sqlx::query(
            r#"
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
            ON CONFLICT DO NOTHING
            "#,
        )
        .execute(&db.0)
        .await
        .expect("backfill de network_snapshots");

        let hourly: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hourly_stats")
            .fetch_one(&db.0)
            .await
            .unwrap();
        if hourly > 0 {
            let backfilled: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM network_snapshots WHERE data ? 'backfilled'",
            )
            .fetch_one(&db.0)
            .await
            .unwrap();
            assert!(backfilled >= 1);
        }

        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-37%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM network_snapshots WHERE data ? 'smoke37'")
            .execute(&db.0)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn feature_extra_counts_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");

        let addr_limited = "smoke-test-node-38a";
        let addr_plain = "smoke-test-node-38b";
        let addr_outgoing = "smoke-test-node-38c";
        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-38%'")
            .execute(&db.0)
            .await
            .unwrap();

        // Entrante con NETWORK_LIMITED y relay = false: cuenta en ambos conteos.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, services, relay)
             VALUES ($1, TRUE, 'ipv4', 'ServiceFlags(NETWORK_LIMITED)', FALSE)",
        )
        .bind(addr_limited)
        .execute(&db.0)
        .await
        .unwrap();
        // Entrante sin NETWORK_LIMITED ni relay: no cuenta.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, services)
             VALUES ($1, TRUE, 'ipv4', 'ServiceFlags(NETWORK)')",
        )
        .bind(addr_plain)
        .execute(&db.0)
        .await
        .unwrap();
        // Saliente con NETWORK_LIMITED y relay = false: no cuenta (no entrante).
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, services, relay)
             VALUES ($1, FALSE, 'ipv4', 'ServiceFlags(NETWORK_LIMITED)', FALSE)",
        )
        .bind(addr_outgoing)
        .execute(&db.0)
        .await
        .unwrap();

        let (network_limited, relay_false) = db
            .get_feature_extra_counts()
            .await
            .expect("conteos extra de features");
        assert!(network_limited >= 1);
        assert!(relay_false >= 1);

        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-38%'")
            .execute(&db.0)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn summary_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");
        create_table_if_not_exists(
            &db,
            "CREATE TABLE IF NOT EXISTS node_daily (address TEXT NOT NULL, day DATE NOT NULL, ok INTEGER NOT NULL DEFAULT 0, fail INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (address, day))",
            "tabla node_daily",
        )
        .await;
        create_table_if_not_exists(
            &db,
            "CREATE TABLE IF NOT EXISTS network_snapshots (snapshot_time TIMESTAMPTZ PRIMARY KEY, data JSONB NOT NULL)",
            "tabla network_snapshots",
        )
        .await;

        let addr_joined = "smoke-test-node-39a";
        let addr_left = "smoke-test-node-39b";
        let addr_neither = "smoke-test-node-39c";
        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-39%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM node_daily WHERE address LIKE 'smoke-test-node-39%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM network_snapshots WHERE data ? 'smoke39'")
            .execute(&db.0)
            .await
            .unwrap();

        // joined: añadido ahora mismo, con éxitos ayer y hoy y ningún éxito
        // anterior a ayer.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, added)
             VALUES ($1, TRUE, 'ipv4', now())",
        )
        .bind(addr_joined)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, ok)
             VALUES ($1, (now() AT TIME ZONE 'UTC')::date - 1, 1),
                    ($1, (now() AT TIME ZONE 'UTC')::date, 1)",
        )
        .bind(addr_joined)
        .execute(&db.0)
        .await
        .unwrap();

        // left: entrante antiguo con éxitos hace dos días y ninguno ayer ni
        // hoy.
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, added)
             VALUES ($1, TRUE, 'ipv4', now() - INTERVAL '10 days')",
        )
        .bind(addr_left)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, ok)
             VALUES ($1, (now() AT TIME ZONE 'UTC')::date - 2, 1)",
        )
        .bind(addr_left)
        .execute(&db.0)
        .await
        .unwrap();

        // ni joined ni left: éxitos hace dos días y hoy (el éxito de hoy lo
        // descarta de `left` y su primer éxito anterior a ayer lo descarta de
        // `joined`).
        sqlx::query(
            "INSERT INTO bnetwork (address, incoming, type, added)
             VALUES ($1, TRUE, 'ipv4', now() - INTERVAL '10 days')",
        )
        .bind(addr_neither)
        .execute(&db.0)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO node_daily (address, day, ok)
             VALUES ($1, (now() AT TIME ZONE 'UTC')::date - 2, 1),
                    ($1, (now() AT TIME ZONE 'UTC')::date, 1)",
        )
        .bind(addr_neither)
        .execute(&db.0)
        .await
        .unwrap();

        // Búsqueda determinista del snapshot más cercano con marcas temporales
        // futuras (no puede existir ningún snapshot real allí).
        let future = chrono::Utc::now() + chrono::Duration::days(3650);
        sqlx::query(
            "INSERT INTO network_snapshots (snapshot_time, data)
             VALUES ($1, '{\"reachable\": 42, \"smoke39\": true}')",
        )
        .bind(future + chrono::Duration::hours(1))
        .execute(&db.0)
        .await
        .unwrap();
        let closest = db
            .get_closest_snapshot_reachable(future)
            .await
            .expect("snapshot más cercano");
        assert_eq!(closest, Some(42));

        // A 5 h del objetivo queda fuera de la tolerancia de ±3 h: None.
        let future2 = future + chrono::Duration::days(1);
        sqlx::query(
            "INSERT INTO network_snapshots (snapshot_time, data)
             VALUES ($1, '{\"reachable\": 43, \"smoke39\": true}')",
        )
        .bind(future2 + chrono::Duration::hours(5))
        .execute(&db.0)
        .await
        .unwrap();
        let closest2 = db
            .get_closest_snapshot_reachable(future2)
            .await
            .expect("snapshot más cercano 2");
        assert_eq!(closest2, None);

        // El payload completo tiene la forma esperada con las tablas sembradas.
        let payload = db.get_summary_payload().await.expect("payload del resumen");
        let reachable = payload["reachable"].as_i64().expect("reachable");
        let total_known = payload["total_known"].as_i64().expect("total_known");
        assert!(reachable >= 3);
        assert!(total_known >= reachable);
        for key in ["ipv4", "ipv6", "onion", "i2p", "cjdns", "yggdrasil"] {
            assert!(
                payload["networks"][key].is_number(),
                "networks.{} debe ser numérico",
                key
            );
        }

        // change.24h debe coincidir con la búsqueda del snapshot más cercano
        // a (now - 24 h), sea cual sea el dato real de la base.
        let expected_24h = db
            .get_closest_snapshot_reachable(chrono::Utc::now() - chrono::Duration::hours(24))
            .await
            .expect("snapshot más cercano de 24h");
        match expected_24h {
            Some(past_reachable) => assert_eq!(
                payload["change"]["24h"].as_i64(),
                Some(reachable - past_reachable)
            ),
            None => assert!(payload["change"]["24h"].is_null()),
        }
        for key in ["7d", "30d"] {
            assert!(
                payload["change"][key].is_null() || payload["change"][key].is_number(),
                "change.{} debe ser null o numérico",
                key
            );
        }

        let churn = payload["churn_24h"].as_object().expect("churn_24h");
        assert!(churn["joined"].as_i64().unwrap_or(0) >= 1);
        assert!(churn["left"].as_i64().unwrap_or(0) >= 1);

        sqlx::query("DELETE FROM bnetwork WHERE address LIKE 'smoke-test-node-39%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM node_daily WHERE address LIKE 'smoke-test-node-39%'")
            .execute(&db.0)
            .await
            .unwrap();
        sqlx::query("DELETE FROM network_snapshots WHERE data ? 'smoke39'")
            .execute(&db.0)
            .await
            .unwrap();
    }

    fn day(seen_clearnet: i64, seen_reachable: i64) -> super::DayCounts {
        super::DayCounts { seen_clearnet, seen_reachable, ..Default::default() }
    }

    #[test]
    fn estimate_nonlistening_calibrates_with_reachable_peers() {
        // 100 no escuchantes y 50 alcanzables vistos; 10 000 alcanzables en
        // total → p = 0,005 → N = 20 000; horquilla ±margen.
        let today = day(100, 50);
        assert_eq!(
            estimate_nonlistening(&today, &[today.clone()], 10_000),
            Some((16_000, 20_000, 25_000))
        );
    }

    #[test]
    fn estimate_nonlistening_needs_a_sample() {
        assert_eq!(estimate_nonlistening(&day(0, 0), &[], 10_000), None);
        assert_eq!(estimate_nonlistening(&day(500, 29), &[], 10_000), None);
        assert_eq!(estimate_nonlistening(&day(500, 100), &[], 0), None);
    }

    #[test]
    fn estimate_nonlistening_range_spans_days_and_never_below_seen() {
        let today = day(100, 50); // 20 000
        let other = day(100, 100); // 10 000
        let small = day(10, 10); // muestra insuficiente: ignorada
        let (low, mid, high) =
            estimate_nonlistening(&today, &[other, small], 10_000).unwrap();
        assert_eq!((low, mid, high), (8_000, 20_000, 25_000));
        // Con pocos alcanzables totales, nunca por debajo de lo observado.
        let (low, mid, high) = estimate_nonlistening(&day(100, 40), &[], 10).unwrap();
        assert_eq!((low, mid, high), (100, 100, 100));
    }

    #[tokio::test]
    async fn nonlistening_smoke_temp() {
        let db = Database::new().await.expect("DB disponible");

        // Ventana = ayer; una fila de historial se siembra 4 días antes.
        // Las IP de prueba llevan el prefijo 'smoke-nl-' y se borran al final.
        let today = chrono::Utc::now().date_naive();
        let window_day = today - chrono::Duration::days(1);
        let history_day = window_day - chrono::Duration::days(4);

        // Si una ejecución anterior falló a mitad, puede quedar alguna fila
        // residual: se limpian antes de leer la base y de sembrar.
        sqlx::query("DELETE FROM inbound_peers WHERE ip LIKE 'smoke-nl-%'")
            .execute(&db.0)
            .await
            .expect("limpieza de filas residuales de nonlistening");

        // La BD puede contener pares reales: la lectura previa fija la base
        // sobre la que se aplican los deltas de la siembra.
        let before = db.get_nonlistening_stats().await.expect("payload base de nonlistening");
        let base = |key: &str| before[key].as_i64().unwrap_or(0);
        let base_clearnet = base("seen_clearnet");
        let base_unknown = base("seen_unknown");
        let base_reachable = base("seen_reachable");
        let base_crawlers = base("crawlers");
        let base_tor = base("tor_i2p_connections");
        let base_seen_on = |day: chrono::NaiveDate| -> i64 {
            let day_str = day.format("%Y-%m-%d").to_string();
            before["history"]
                .as_array()
                .and_then(|history| {
                    history
                        .iter()
                        .find(|entry| entry["day"].as_str() == Some(day_str.as_str()))
                })
                .and_then(|entry| entry["seen_clearnet"].as_i64())
                .unwrap_or(0)
        };

        sqlx::query(
            r#"
            INSERT INTO inbound_peers (
                day, ip, net, soft, services, start_height, relay,
                connections, first_seen, last_seen, reachable, crawler,
                sent_getaddr, sent_inv, duration_s
            ) VALUES
                ($1, 'smoke-nl-a', 'ipv4', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), FALSE, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-a', 'ipv4', '/Satoshi:30.0.0/', '', 870040, TRUE, 2, now(), now(), FALSE, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-a', 'ipv4', '/Satoshi:29.0.0/', '', 870000, TRUE, 1, now(), now(), FALSE, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-b', 'ipv4', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), NULL, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-c', 'ipv4', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), TRUE, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-d', 'ipv4', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), FALSE, TRUE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-tor', 'local', '/Satoshi:30.0.0/', '', 870000, TRUE, 7, now(), now(), NULL, FALSE, FALSE, FALSE, 60),
                ($1, 'smoke-nl-e', 'ipv6', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), FALSE, FALSE, FALSE, FALSE, 60),
                ($2, 'smoke-nl-a', 'ipv4', '/Satoshi:30.0.0/', '', 870000, TRUE, 1, now(), now(), FALSE, FALSE, FALSE, FALSE, 60)
            "#,
        )
        .bind(window_day)
        .bind(history_day)
        .execute(&db.0)
        .await
        .expect("siembra de prueba de nonlistening");

        let payload = db.get_nonlistening_stats().await.expect("payload de nonlistening");

        // smoke-nl-a con alturas 870000 y 870040 cae en la misma franja de
        // 144 bloques (mismo nodo); el soft distinto y la franja ipv6 son
        // nodos nuevos; la alcanzable y la crawler no cuentan.
        assert_eq!(payload["seen_clearnet"].as_i64(), Some(base_clearnet + 3));
        assert_eq!(payload["seen_unknown"].as_i64(), Some(base_unknown + 1));
        assert_eq!(payload["crawlers"].as_i64(), Some(base_crawlers + 1));
        assert_eq!(payload["tor_i2p_connections"].as_i64(), Some(base_tor + 7));

        // window_end: medianoche UTC de hoy (cierre de la ventana).
        let expected_window_end = today
            .and_hms_opt(0, 0, 0)
            .expect("la medianoche UTC es una hora válida")
            .and_utc()
            .to_rfc3339();
        assert_eq!(payload["window_end"].as_str(), Some(expected_window_end.as_str()));

        // La estimación debe coincidir con la función pura sobre los mismos
        // contadores del payload (con pares reales en la BD no puede fijarse
        // un valor exacto).
        assert_eq!(payload["seen_reachable"].as_i64(), Some(base_reachable + 1));
        let history = payload["history"].as_array().expect("history");
        let expected_estimate = super::estimate_nonlistening(
            &super::DayCounts {
                seen_clearnet: payload["seen_clearnet"].as_i64().unwrap_or(0),
                seen_reachable: payload["seen_reachable"].as_i64().unwrap_or(0),
                ..Default::default()
            },
            &history
                .iter()
                .filter_map(|entry| {
                    Some(super::DayCounts {
                        seen_clearnet: entry["seen_clearnet"].as_i64()?,
                        seen_reachable: entry["seen_reachable"].as_i64()?,
                        ..Default::default()
                    })
                })
                .collect::<Vec<_>>(),
            payload["reachable_clearnet"].as_i64().unwrap_or(0),
        );
        let actual_estimate = payload["estimate"].as_object().map(|estimate| {
            (
                estimate["low"].as_i64().unwrap_or_default(),
                estimate["mid"].as_i64().unwrap_or_default(),
                estimate["high"].as_i64().unwrap_or_default(),
            )
        });
        assert_eq!(actual_estimate, expected_estimate);

        // Historial de 7 días con los valores sembrados en sus días.
        assert_eq!(history.len(), 7);
        let seen_on = |day: chrono::NaiveDate| -> i64 {
            let day_str = day.format("%Y-%m-%d").to_string();
            history
                .iter()
                .find(|entry| entry["day"].as_str() == Some(day_str.as_str()))
                .and_then(|entry| entry["seen_clearnet"].as_i64())
                .expect("día del historial")
        };
        assert_eq!(seen_on(window_day), base_clearnet + 3);
        assert_eq!(seen_on(history_day), base_seen_on(history_day) + 1);

        assert_eq!(
            payload["method"].as_str(),
            Some(super::NONLISTENING_METHOD)
        );

        sqlx::query("DELETE FROM inbound_peers WHERE ip LIKE 'smoke-nl-%'")
            .execute(&db.0)
            .await
            .expect("limpieza de prueba de nonlistening");
    }
}
