use anyhow::{Context, Result};
use arc_swap::ArcSwap;
use axum::extract::{ConnectInfo, Path, Query};
use axum::{routing::get, Json, Router};
use flate2::read::GzDecoder;
use futures::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::fs::File;
use std::net::IpAddr;
use std::sync::{Arc, OnceLock};
use std::time::{Instant, SystemTime};
use tar::Archive;
use tokio::sync::broadcast;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use tokio_cron_scheduler::{Job, JobScheduler};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

#[path = "common/common.rs"]
pub mod common;
#[path = "database/db.rs"]
pub mod db;
#[path = "p2p/p2p.rs"]
pub mod p2p;
#[path = "p2p/probe.rs"]
pub mod probe;
#[path = "p2p/inbound.rs"]
pub mod inbound;
#[path = "p2p/watch.rs"]
pub mod watch;
pub mod donate;
pub mod blocks;
pub mod badge;
use crate::db::NodeToScan;

#[derive(Serialize)]
struct Stats {
    total_nodes: i64,
    incoming_nodes: i64,
    archive_nodes: i64,
    ipv4_nodes: i64,
    ipv6_nodes: i64,
    tor_nodes: i64,
    i2p_nodes: i64,
    core30_nodes: i64,
    knots_nodes: i64,
    updated_at: String,
}

struct StatsCache {
    stats: ArcSwap<serde_json::Value>,
    incoming_stats: ArcSwap<serde_json::Value>,
    country_stats: ArcSwap<serde_json::Value>,
    provider_stats: ArcSwap<serde_json::Value>,
    health_stats: ArcSwap<serde_json::Value>,
    features_extra: ArcSwap<serde_json::Value>,
    software_stats: ArcSwap<serde_json::Value>,
    decentralization_stats: ArcSwap<serde_json::Value>,
    cluster_stats: ArcSwap<serde_json::Value>,
    summary_stats: ArcSwap<serde_json::Value>,
    nonlistening_stats: ArcSwap<serde_json::Value>,
}

impl Default for StatsCache {
    fn default() -> Self {
        Self {
            stats: ArcSwap::from(Arc::new(
                serde_json::to_value(zero_stats())
                    .expect("Las estadísticas iniciales siempre se serializan"),
            )),
            incoming_stats: ArcSwap::from(Arc::new(json!([]))),
            country_stats: ArcSwap::from(Arc::new(json!({
                "geolocated_nodes": 0,
                "listening_nodes": 0,
                "countries": []
            }))),
            provider_stats: ArcSwap::from(Arc::new(json!({
                "geolocated_nodes": 0,
                "providers": [],
                "top5_share": 0.0,
                "top10_share": 0.0
            }))),
            health_stats: ArcSwap::from(Arc::new(json!({
                "listening_nodes": 0,
                "services": {
                    "full_archive": 0,
                    "pruned": 0,
                    "witness": 0,
                    "compact_filters": 0,
                    "bloom": 0,
                    "p2p_v2": 0
                },
                "v2_transport_share": 0.0,
                "tip_height": null,
                "sync": {
                    "synced": 0,
                    "behind_1_144": 0,
                    "behind_145_1008": 0,
                    "far_behind": 0,
                    "ahead_or_invalid": 0
                },
                "protocol_versions": []
            }))),
            features_extra: ArcSwap::from(Arc::new(json!({
                "network_limited": 0,
                "relay_false": 0
            }))),
            software_stats: ArcSwap::from(Arc::new(json!({
                "reachable": 0,
                "clients": [],
                "versions": [],
                "core_latest_major": null,
                "core_majors": [],
                "core_eol_nodes": 0,
                "core_eol_share": 0.0,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }))),
            decentralization_stats: ArcSwap::from(Arc::new(json!({
                "geolocated": 0,
                "reachable": 0,
                "anonymous_share": 0.0,
                "countries": [],
                "providers": [],
                "nakamoto_country": null,
                "nakamoto_asn": null,
                "hhi_asn": 0.0,
                "hosting_share": 0.0,
                "residential_share": 100.0,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }))),
            cluster_stats: ArcSwap::from(Arc::new(json!({
                "clusters": [],
                "nodes_in_clusters": 0,
                "cluster_count": 0,
                "reachable": 0,
                "estimated_operators": 0,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }))),
            summary_stats: ArcSwap::from(Arc::new(json!({
                "reachable": 0,
                "total_known": 0,
                "networks": {
                    "ipv4": 0,
                    "ipv6": 0,
                    "onion": 0,
                    "i2p": 0,
                    "cjdns": 0,
                    "yggdrasil": 0
                },
                "change": {"24h": null, "7d": null, "30d": null},
                "churn_24h": null,
                "tip_height": null,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }))),
            nonlistening_stats: ArcSwap::from(Arc::new(db::zero_nonlistening_payload())),
        }
    }
}

/// Caché del export CSV público: el cuerpo generado se conserva durante
/// 10 minutos para que las descargas repetidas no golpeen la BBDD.
struct ExportCache {
    nodes_csv: ArcSwap<Option<(Instant, axum::body::Bytes)>>,
}

impl Default for ExportCache {
    fn default() -> Self {
        Self {
            nodes_csv: ArcSwap::from(Arc::new(None)),
        }
    }
}

fn zero_stats() -> Stats {
    Stats {
        total_nodes: 0,
        incoming_nodes: 0,
        archive_nodes: 0,
        ipv4_nodes: 0,
        ipv6_nodes: 0,
        tor_nodes: 0,
        i2p_nodes: 0,
        core30_nodes: 0,
        knots_nodes: 0,
        updated_at: chrono::Utc::now().to_rfc3339(),
    }
}

async fn refresh_stats_cache(db: &db::Database, cache: &StatsCache) {
    let (
        stats_res,
        incoming_res,
        country_res,
        provider_res,
        health_res,
        features_extra_res,
        software_res,
        decentralization_res,
        cluster_res,
        summary_res,
        nonlistening_res,
    ) = tokio::join!(
        db.get_combined_stats(),
        db.get_incoming_stats_by_protocol(),
        db.get_country_stats(),
        db.get_provider_stats(),
        db.get_network_health_stats(),
        db.get_feature_extra_counts(),
        db.get_incoming_soft_counts(),
        db.get_decentralization_stats(),
        db.get_cluster_stats(),
        db.get_summary_payload(),
        db.get_nonlistening_stats()
    );

    match stats_res {
        Ok(stats) => {
            let payload = Stats {
                total_nodes: stats.total_nodes,
                incoming_nodes: stats.incoming_nodes,
                archive_nodes: stats.archive_nodes,
                ipv4_nodes: stats.ipv4_nodes,
                ipv6_nodes: stats.ipv6_nodes,
                tor_nodes: stats.tor_nodes,
                i2p_nodes: stats.i2p_nodes,
                core30_nodes: stats.core30_nodes,
                knots_nodes: stats.knots_nodes,
                updated_at: chrono::Utc::now().to_rfc3339(),
            };
            match serde_json::to_value(payload) {
                Ok(value) => cache.stats.store(Arc::new(value)),
                Err(e) => tracing::warn!("[Stats] Fallo al serializar las estadísticas: {}", e),
            }
        }
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular las estadísticas; se mantiene el último valor: {}",
                e
            );
        }
    }

    match incoming_res {
        Ok(incoming) => cache.incoming_stats.store(Arc::new(json!(incoming))),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular incoming_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match country_res {
        Ok(country) => cache.country_stats.store(Arc::new(json!(country))),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular country_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match provider_res {
        Ok(provider) => cache.provider_stats.store(Arc::new(json!(provider))),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular provider_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    // El tip_height se reutiliza del bloque de salud; si ese cálculo falló,
    // se conserva el último valor cacheado.
    let tip_height = match &health_res {
        Ok(health) => health.get("tip_height").cloned(),
        Err(_) => cache.health_stats.load_full().get("tip_height").cloned(),
    };

    match health_res {
        Ok(health) => cache.health_stats.store(Arc::new(health)),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular health_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match features_extra_res {
        Ok((network_limited, relay_false)) => cache.features_extra.store(Arc::new(json!({
            "network_limited": network_limited,
            "relay_false": relay_false
        }))),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular features_extra; se mantiene el último valor: {}",
                e
            );
        }
    }

    match software_res {
        Ok(rows) => {
            let mut payload = common::aggregate_software_stats(&rows);
            payload["updated_at"] = json!(chrono::Utc::now().to_rfc3339());
            cache.software_stats.store(Arc::new(payload));
        }
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular software_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match decentralization_res {
        Ok(mut payload) => {
            payload["updated_at"] = json!(chrono::Utc::now().to_rfc3339());
            cache.decentralization_stats.store(Arc::new(payload));
        }
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular decentralization_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match cluster_res {
        Ok(mut payload) => {
            payload["updated_at"] = json!(chrono::Utc::now().to_rfc3339());
            cache.cluster_stats.store(Arc::new(payload));
        }
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular cluster_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match summary_res {
        Ok(mut payload) => {
            payload["tip_height"] = tip_height.unwrap_or(serde_json::Value::Null);
            payload["updated_at"] = json!(chrono::Utc::now().to_rfc3339());
            cache.summary_stats.store(Arc::new(payload));
        }
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular summary_stats; se mantiene el último valor: {}",
                e
            );
        }
    }

    match nonlistening_res {
        Ok(payload) => cache.nonlistening_stats.store(Arc::new(payload)),
        Err(e) => {
            tracing::warn!(
                "[Stats] Fallo al calcular nonlistening_stats; se mantiene el último valor: {}",
                e
            );
        }
    }
}

async fn run_stats_cache_task(db: db::Database, cache: Arc<StatsCache>) {
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    // El primer tick de un interval es inmediato; se descarta porque el cálculo
    // inicial ya se realizó en el arranque, antes de empezar a servir peticiones.
    interval.tick().await;
    loop {
        interval.tick().await;
        refresh_stats_cache(&db, &cache).await;
    }
}

/// ¿CRAWLY_MODE activa el modo escucha? Solo "listener" (sin distinguir
/// mayúsculas y con los espacios recortados) lo activa; cualquier otro valor
/// o su ausencia deja el modo normal. Función pura: no lee variables de
/// entorno.
fn listener_mode_from(v: Option<&str>) -> bool {
    v.map(str::trim)
        .map(|mode| mode.eq_ignore_ascii_case("listener"))
        .unwrap_or(false)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    let database_url =
        env::var("DATABASE_URL").expect("La variable de entorno DATABASE_URL debe estar definida");

    // Modo escucha: escucha pasiva y anuncio saliente, sin crawler ni API
    // pública. La BBDD se usa con un pool reducido (3 conexiones).
    let listener_mode = listener_mode_from(env::var("CRAWLY_MODE").ok().as_deref());

    let pool = PgPoolOptions::new()
        .max_connections(if listener_mode { 3 } else { 50 })
        .connect(&database_url)
        .await?;

    let db = Arc::new(crate::db::Database(pool));

    if listener_mode {
        return run_listener_mode(db).await;
    }

    let (shutdown_tx, _) = broadcast::channel(1);

    let semaphore = Arc::new(Semaphore::new(100));

    tracing::info!("Ejecutando migraciones de la base de datos...");
    sqlx::migrate!().run(&db.0).await?;
    tracing::info!("Migraciones completadas.");

    match db.get_total_nodes_count().await {
        Ok(count) => {
            if count == 0 {
                tracing::info!("Base de datos vacía. Añadiendo nodos semilla...");
                let initial_nodes = crate::common::first_nodes();
                tracing::info!("Insertando {} nodos semilla...", initial_nodes.len());

                for node in initial_nodes {
                    let addr_type = if node.is_ipv4() { "ipv4" } else { "ipv6" };
                    let address = node.ip().to_string();
                    let port = node.port();

                    if let Err(e) = db.upsert_addrv2_node(addr_type, &address, port, "").await {
                        tracing::warn!("Fallo al insertar nodo semilla {}: {}", address, e);
                    }
                }
                tracing::info!("Nodos semilla insertados.");
            } else {
                tracing::info!("La base de datos ya existe y contiene {} nodos.", count);
            }
        }
        Err(e) => {
            anyhow::bail!("Fallo crítico al contar nodos en la BBDD: {}", e);
        }
    }

    let stats_cache = Arc::new(StatsCache::default());
    let export_cache = Arc::new(ExportCache::default());
    tracing::info!("Calculando las estadísticas iniciales para la caché...");
    refresh_stats_cache(&db, &stats_cache).await;

    let app_state = db.clone();
    donate::init_from_env();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/stats", get(get_stats))
        .route("/api/nodes", get(get_recent_nodes_api))
        .route("/api/node/{address}", get(find_node_api))
        .route("/api/software_stats", get(get_software_stats))
        .route("/api/software_history", get(get_software_history))
        .route("/api/incoming_stats", get(get_incoming_stats_api))
        .route("/api/stats/history", get(get_historical_stats))
        .route("/api/stats/countries", get(get_countries_api))
        .route("/api/stats/providers", get(get_providers_api))
        .route("/api/stats/health", get(get_health_api))
        .route("/api/v2/features", get(get_features_v2_api))
        .route("/api/v2/software", get(get_software_v2_api))
        .route("/api/v2/decentralization", get(get_decentralization_v2_api))
        .route("/api/v2/clusters", get(get_clusters_v2_api))
        .route("/api/v2/summary", get(get_summary_v2_api))
        .route("/api/v2/nonlistening", get(get_nonlistening_v2_api))
        .route("/api/v2/events/stats", get(get_events_stats_v2_api))
        .route("/api/v2/blocks", get(blocks::blocks_api))
        .route("/api/v2/propagation", get(blocks::propagation_api))
        .route("/api/v2/node/{address}", get(find_node_v2_api))
        .route("/api/v2/badge/{address}", get(badge::badge_api))
        .route("/api/v2/history", get(get_history_v2_api))
        .route("/api/v2/export/nodes.csv", get(export_nodes_csv_api))
        .route(
            "/api/v2/export/snapshots.json",
            get(export_snapshots_json_api),
        )
        .route("/api/v2/check", get(check_node_api))
        .route("/api/v2/donate", get(donate::donate_api))
        .route("/api/v2/donate/qr.svg", get(donate::donate_qr_api))
        .route("/api/nodes/search", get(search_nodes_api))
        // Ninguna petición HTTP puede ocupar una conexión de la BD más de 30 s.
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            std::time::Duration::from_secs(30),
        ))
        .layer(CorsLayer::permissive())
        .layer(axum::Extension(app_state))
        .layer(axum::Extension(stats_cache.clone()))
        .layer(axum::Extension(export_cache))
        .fallback_service(ServeDir::new("public"));

    let server_host = env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let server_port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{}:{}", server_host, server_port)
        .parse::<std::net::SocketAddr>()
        .with_context(|| {
            format!(
                "SERVER_HOST/SERVER_PORT no forman una dirección válida: {}:{}",
                server_host, server_port
            )
        })?;

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("Fallo al hacer bind del servidor web en {}", addr))?;
    tracing::info!("Servidor web escuchando en {}", addr);

    tokio::spawn(async move {
        if let Err(e) = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        {
            tracing::error!("Fallo en el servidor web: {}", e);
        }
    });

    let db_clone_listener = db.clone();
    let shutdown_rx_listener = shutdown_tx.subscribe();
    tokio::spawn(async move {
        run_listener_task(
            crate::db::Database(db_clone_listener.0.clone()),
            shutdown_rx_listener,
            false,
        )
        .await;
    });

    let db_clone_crawler = db.clone();
    let shutdown_rx_crawler = shutdown_tx.subscribe();
    let semaphore_clone = semaphore.clone();
    tokio::spawn(async move {
        run_crawler_task(
            crate::db::Database(db_clone_crawler.0.clone()),
            semaphore_clone,
            shutdown_rx_crawler,
        )
        .await;
    });

    let geo_ip_reader = common::GeoIpReader::new()?;
    let asn_reader = common::GeoIpAsnReader::new()?;

    let sched = JobScheduler::new().await?;
    let db_clone_snapshot = db.clone();

    sched
        .add(Job::new_async("0 0 * * * *", move |_uuid, _l| {
            let db = db_clone_snapshot.clone();
            Box::pin(async move {
                if let Err(e) = take_hourly_snapshot(crate::db::Database(db.0.clone())).await {
                    tracing::error!("Fallo al tomar snapshot horario: {}", e);
                }
            })
        })?)
        .await?;

    sched.start().await?;

    tokio::spawn(run_stats_cache_task((*db).clone(), stats_cache.clone()));
    tokio::spawn(run_db_cleanup_task((*db).clone(), shutdown_tx.subscribe()));
    // Repaso de geolocalización de todas las IP: al arrancar y tras cada
    // actualización de las bases GeoIP (antes solo se geolocalizaban los
    // nodos nuevos, con lo que el país/ASN se quedaba el de su descubrimiento).
    let regeo_pending = Arc::new(std::sync::atomic::AtomicBool::new(true));
    tokio::spawn(run_ip_enrichment_task(
        (*db).clone(),
        geo_ip_reader.clone(),
        asn_reader.clone(),
        regeo_pending.clone(),
    ));
    tokio::spawn(run_geoip_update_task(
        geo_ip_reader.clone(),
        asn_reader.clone(),
        regeo_pending.clone(),
    ));
    tokio::spawn(run_inbound_flush_task((*db).clone()));
    tokio::spawn(crate::watch::run_watch_task((*db).clone(), watch_peers_from_env()));

    // Rotación de la dirección de donación cuando recibe fondos
    // (solo si la clave de la cuenta está configurada).
    if let Some(xpub) = donate::init_from_env() {
        tokio::spawn(run_donation_rotation_task((*db).clone(), xpub));
    }

    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("Recibida señal de terminación (Ctrl+C)"),
        Err(err) => tracing::error!("Error escuchando señal de terminación: {}", err),
    }

    let _ = shutdown_tx.send(());

    tokio::time::sleep(Duration::from_secs(2)).await;
    tracing::info!("Apagado completado.");

    Ok(())
}

async fn run_db_cleanup_task(db: db::Database, mut shutdown_rx: broadcast::Receiver<()>) {
    let mut interval = tokio::time::interval(Duration::from_secs(3600));
    loop {
        tokio::select! {
            _ = interval.tick() => {
                tracing::info!("[Mantenimiento] Ejecutando limpieza de la base de datos...");
                if let Err(e) = db.clean_db().await {
                    tracing::error!("[Mantenimiento] Fallo al limpiar la base de datos: {}", e);
                }
                if let Err(e) = db.clean_node_daily().await {
                    tracing::error!(
                        "[Mantenimiento] Fallo al limpiar node_daily: {}",
                        e
                    );
                }
                if let Err(e) = db.clean_network_snapshots().await {
                    tracing::error!(
                        "[Mantenimiento] Fallo al limpiar network_snapshots: {}",
                        e
                    );
                }
                if let Err(e) = db.clean_inbound_peers().await {
                    tracing::error!(
                        "[Mantenimiento] Fallo al limpiar inbound_peers: {}",
                        e
                    );
                }
                if let Err(e) = db.clean_address_events().await {
                    tracing::error!(
                        "[Mantenimiento] Fallo al limpiar address_events: {}",
                        e
                    );
                }
                if let Err(e) = db.clean_block_announcements().await {
                    tracing::error!(
                        "[Mantenimiento] Fallo al limpiar block_announcements: {}",
                        e
                    );
                }
            }
            _ = shutdown_rx.recv() => {
                tracing::info!("[Mantenimiento] Tarea de limpieza terminando...");
                break;
            }
        }
    }
}

async fn run_ip_enrichment_task(
    db: db::Database,
    city_reader: common::GeoIpReader,
    asn_reader: common::GeoIpAsnReader,
    regeo_pending: Arc<std::sync::atomic::AtomicBool>,
) {
    use std::sync::atomic::Ordering;
    let mut interval = tokio::time::interval(Duration::from_secs(300));
    // Cursor del repaso completo (por dirección, en lotes de 2000).
    let mut regeo_cursor = String::new();
    let mut regeo_changed: u64 = 0;

    loop {
        interval.tick().await;

        if regeo_pending.load(Ordering::Relaxed) {
            match db.ip_addresses_after(&regeo_cursor, 2000).await {
                Ok(batch) => {
                    for ip_str in &batch {
                        if let Ok(ip_addr) = ip_str.parse::<IpAddr>() {
                            let geo = city_reader.lookup(ip_addr).unwrap_or_default();
                            let asn = asn_reader.lookup(ip_addr).unwrap_or_default();
                            // Sin dato en ninguna base: se conserva lo que haya.
                            if geo.country.is_empty() && asn.isp.is_empty() {
                                continue;
                            }
                            match db
                                .refresh_ip_info(
                                    ip_str,
                                    &geo.country,
                                    &geo.city,
                                    geo.latitude,
                                    geo.longitude,
                                    &asn.isp,
                                    &asn.asn.to_string(),
                                )
                                .await
                            {
                                Ok(true) => regeo_changed += 1,
                                Ok(false) => {}
                                Err(e) => tracing::error!(
                                    "[Mantenimiento] Fallo al regeolocalizar {}: {}",
                                    ip_str,
                                    e
                                ),
                            }
                        }
                    }
                    if batch.len() < 2000 {
                        tracing::info!(
                            "[Mantenimiento] Repaso de GeoIP terminado: {} direcciones cambiaron de país o proveedor.",
                            regeo_changed
                        );
                        regeo_pending.store(false, Ordering::Relaxed);
                        regeo_cursor.clear();
                        regeo_changed = 0;
                    } else if let Some(last) = batch.last() {
                        regeo_cursor = last.clone();
                    }
                }
                Err(e) => tracing::error!("[Mantenimiento] Fallo al leer IPs para el repaso de GeoIP: {}", e),
            }
        }

        if let Ok(ips) = db.ip_info_list().await {
            if ips.is_empty() {
                continue;
            }

            tracing::info!(
                "[Mantenimiento] Enriqueciendo {} direcciones IP.",
                ips.len()
            );
            for ip_str in ips {
                if let Ok(ip_addr) = ip_str.parse::<IpAddr>() {
                    let geo_info = city_reader.lookup(ip_addr).unwrap_or_default();
                    let asn_info = asn_reader.lookup(ip_addr).unwrap_or_default();
                    let isp = &asn_info.isp;
                    let asn_str = asn_info.asn.to_string();

                    if let Err(e) = db
                        .update_ip_info(
                            &ip_str,
                            &geo_info.country,
                            &geo_info.city,
                            geo_info.latitude,
                            geo_info.longitude,
                            isp,
                            &asn_str,
                        )
                        .await
                    {
                        tracing::error!(
                            "[Mantenimiento] Fallo al actualizar info de IP {}: {}",
                            ip_str,
                            e
                        );
                    }
                }
            }
        }
    }
}

async fn run_geoip_update_task(
    city_reader: common::GeoIpReader,
    asn_reader: common::GeoIpAsnReader,
    regeo_pending: Arc<std::sync::atomic::AtomicBool>,
) {
    let client = reqwest::Client::new();
    let license_key = match std::env::var("MAXMIND_LICENSE_KEY") {
        Ok(key) => key,
        Err(_) => {
            tracing::error!("[Mantenimiento] MAXMIND_LICENSE_KEY no encontrada. La actualización automática de GeoIP está desactivada.");
            return;
        }
    };

    // Cada base se comprueba por separado al arrancar y luego cada 6 horas, y
    // se descarga si falta o tiene más de 7 días. Antes la ASN solo se
    // actualizaba tras 7 días seguidos sin reiniciar (nunca: se despliega más
    // a menudo) y seguía siendo la de sept. 2025.
    let mut interval = tokio::time::interval(Duration::from_secs(60 * 60 * 6));
    loop {
        interval.tick().await;

        if geoip_db_is_stale("GeoLite2-City.mmdb") {
            if update_geoip_db(
                &client,
                &license_key,
                "GeoLite2-City",
                "GeoLite2-City.mmdb",
                || city_reader.reload(),
            )
            .await
            {
                regeo_pending.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            sleep(Duration::from_secs(5)).await;
        }

        if geoip_db_is_stale("GeoLite2-ASN.mmdb") {
            if update_geoip_db(
                &client,
                &license_key,
                "GeoLite2-ASN",
                "GeoLite2-ASN.mmdb",
                || asn_reader.reload(),
            )
            .await
            {
                regeo_pending.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
}

/// Descarga e instala una base de datos MaxMind, recarga su lector y registra
/// el resultado de la operación completa.
async fn update_geoip_db<F>(
    client: &reqwest::Client,
    license_key: &str,
    edition_id: &str,
    final_filename: &str,
    reload: F,
) -> bool
where
    F: FnOnce() -> anyhow::Result<()>,
{
    if let Err(e) =
        download_and_update_maxmind_db(client, license_key, edition_id, final_filename).await
    {
        tracing::error!("GeoIP: fallo al actualizar {}: {}", edition_id, e);
        return false;
    }
    if let Err(e) = reload() {
        tracing::error!("GeoIP: fallo al recargar {}: {}", edition_id, e);
        return false;
    }
    tracing::info!("GeoIP: {} actualizada", edition_id);
    true
}

/// Devuelve true si el archivo mmdb de GeoIP no existe o su última
/// modificación tiene más de 7 días.
fn geoip_db_is_stale(final_filename: &str) -> bool {
    const MAX_AGE: std::time::Duration = std::time::Duration::from_secs(60 * 60 * 24 * 7);
    let path = match common::get_geoip_db_path(final_filename) {
        Ok(path) => path,
        Err(_) => return true,
    };
    let modified = std::fs::metadata(&path)
        .ok()
        .and_then(|metadata| metadata.modified().ok());
    match modified {
        Some(modified) => modified.elapsed().map_or(true, |age| age > MAX_AGE),
        None => true,
    }
}

/// Busca en `dir` un archivo cuyo nombre sea `filename` o termine en ".mmdb",
/// recorriendo subdirectorios hasta una profundidad máxima de 3 niveles.
fn find_mmdb_file(dir: &std::path::Path, filename: &str) -> Option<std::path::PathBuf> {
    find_mmdb_file_recursive(dir, filename, 0)
}

fn find_mmdb_file_recursive(
    dir: &std::path::Path,
    filename: &str,
    depth: usize,
) -> Option<std::path::PathBuf> {
    if depth > 3 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if let Some(found) = find_mmdb_file_recursive(&path, filename, depth + 1) {
                return Some(found);
            }
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .map_or(false, |name| name == filename || name.ends_with(".mmdb"))
        {
            return Some(path);
        }
    }
    None
}

async fn download_and_update_maxmind_db(
    client: &reqwest::Client,
    license_key: &str,
    edition_id: &str,
    final_filename: &str,
) -> Result<()> {
    tracing::info!("[Mantenimiento] Descargando {}...", edition_id);

    let download_url = format!(
        "https://download.maxmind.com/app/geoip_download?edition_id={}&license_key={}&suffix=tar.gz",
        edition_id, license_key
    );

    let response = client.get(&download_url).send().await?;
    if !response.status().is_success() {
        // El mensaje incluye solo el estado HTTP; nunca la URL completa ni la license key.
        anyhow::bail!(
            "Descarga de {} fallida: el servidor respondió con estado HTTP {}",
            edition_id,
            response.status()
        );
    }
    let content = response.bytes().await?;
    let temp_tar_path = std::env::temp_dir().join(format!("{}.tar.gz", edition_id));
    let mut temp_tar_file = tokio::fs::File::create(&temp_tar_path).await?;
    tokio::io::copy(&mut content.as_ref(), &mut temp_tar_file).await?;

    let temp_extract_path = std::env::temp_dir().join(format!("{}_extract", edition_id));
    let tar_path_clone = temp_tar_path.clone();
    let extract_path_for_task = temp_extract_path.clone();

    tokio::task::spawn_blocking(move || -> Result<(), std::io::Error> {
        let tar_gz = File::open(tar_path_clone)?;
        let tar = GzDecoder::new(tar_gz);
        let mut archive = Archive::new(tar);
        std::fs::create_dir_all(&extract_path_for_task)?;
        archive.unpack(&extract_path_for_task)?;
        Ok(())
    })
    .await??;

    // El tar.gz de MaxMind incluye un subdirectorio (p. ej.
    // GeoLite2-City_20261210/GeoLite2-City.mmdb), así que la búsqueda es
    // recursiva en lugar de limitarse al nivel superior del directorio de
    // extracción.
    let mmdb_path = match find_mmdb_file(&temp_extract_path, final_filename) {
        Some(path) => path,
        None => {
            let _ = tokio::fs::remove_file(&temp_tar_path).await;
            let _ = tokio::fs::remove_dir_all(&temp_extract_path).await;
            anyhow::bail!("no .mmdb found in archive");
        }
    };

    // Se escribe en la misma ruta desde la que el lector carga el archivo.
    let final_path = common::get_geoip_db_path(final_filename)?;
    if let Some(parent) = final_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // El archivo descomprimido está en temp_dir(), que puede pertenecer a
    // otro filesystem: primero se copia junto al destino y después se
    // renombra, lo cual es atómico dentro del mismo filesystem.
    let tmp_final_path = std::path::PathBuf::from(format!("{}.tmp", final_path.display()));

    tracing::info!(
        "[Mantenimiento] Guardando {} en {}",
        final_filename,
        final_path.display()
    );
    tokio::fs::copy(&mmdb_path, &tmp_final_path).await?;
    tokio::fs::rename(&tmp_final_path, &final_path).await?;

    let _ = tokio::fs::remove_file(&temp_tar_path).await;
    let _ = tokio::fs::remove_dir_all(&temp_extract_path).await;

    Ok(())
}

async fn health_check(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    match sqlx::query("SELECT 1").execute(&db.0).await {
        Ok(_) => (
            axum::http::StatusCode::OK,
            Json(json!({
                "status": "healthy",
                "service": "bnetwork",
                "version": env!("CARGO_PKG_VERSION"),
                "db": "ok"
            })),
        ),
        Err(e) => {
            tracing::error!("Fallo al verificar la base de datos en /health: {}", e);
            (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "unhealthy",
                    "service": "bnetwork",
                    "version": env!("CARGO_PKG_VERSION"),
                    "db": "error"
                })),
            )
        }
    }
}

async fn get_stats(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    Json(cache.stats.load_full())
}

/// Normaliza la dirección recibida en la URL para poder buscarla por su
/// columna `address`: elimina el puerto de las formas "host:puerto" y
/// "[ipv6]:puerto", y los corchetes de una IPv6 entre corchetes. Una IPv6
/// sin corchetes (con varios ':') se deja intacta.
pub(crate) fn normalize_node_address(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        return match rest.split_once("]:") {
            Some((host, _port)) => host.to_string(),
            None if rest.ends_with(']') => rest[..rest.len() - 1].to_string(),
            None => trimmed.to_string(),
        };
    }
    match trimmed.split_once(':') {
        Some((host, port)) if !host.is_empty() && !port.contains(':') => host.to_string(),
        _ => trimmed.to_string(),
    }
}

async fn find_node_api(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
    Path(address): Path<String>,
) -> impl axum::response::IntoResponse {
    let address = normalize_node_address(&address);
    tracing::debug!(
        "Buscando nodo. IP recibida de la URL: '{}', longitud: {}",
        address,
        address.len()
    );

    match db.find_node_by_address(&address).await {
        Ok(Some(node)) => Ok(Json(node)),
        Ok(None) => Err(axum::http::StatusCode::NOT_FOUND),
        Err(_) => Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_software_stats(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    match db.get_software_version_stats().await {
        Ok(stats) => (axum::http::StatusCode::OK, Json(stats)),
        Err(e) => {
            tracing::error!("Fallo al obtener stats de software: {:?}", e);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(vec![]))
        }
    }
}

/// `skip_db_info` se pasa a p2p::handle_connection: en el modo escucha la
/// BBDD es de solo lectura para bnetwork y la info del par entrante no se
/// guarda allí (record_inbound_peer sí se ejecuta).
async fn run_listener_task(
    db: db::Database,
    mut shutdown_rx: broadcast::Receiver<()>,
    skip_db_info: bool,
) {
    let listener = match tokio::net::TcpListener::bind("0.0.0.0:8333").await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("[Listener] Fallo al iniciar listener en puerto 8333: {}. La escucha pasiva está desactivada.", e);
            return;
        }
    };
    tracing::info!("[Listener] Escuchando conexiones Bitcoin entrantes en el puerto 8333...");

    let connection_semaphore = Arc::new(Semaphore::new(128));

    loop {
        tokio::select! {
            Ok((socket, addr)) = listener.accept() => {
                let permit = match connection_semaphore.clone().try_acquire_owned() {
                    Ok(permit) => permit,
                    Err(_) => {
                        tracing::debug!("[Listener] Límite de conexiones entrantes simultáneas alcanzado. Rechazando conexión desde: {}", addr);
                        continue;
                    }
                };

                tracing::debug!("[Listener] Nueva conexión entrante aceptada desde: {}", addr);
                let db_clone = db.clone();

                tokio::spawn(async move {
                    let _permit = permit;

                    match tokio::time::timeout(
                        Duration::from_secs(30),
                        p2p::handle_connection(&db_clone, socket, addr, skip_db_info),
                    )
                    .await
                    {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            tracing::warn!("[Listener] Conversación entrante con {} falló: {}", addr, e);
                        }
                        Err(_) => {
                            tracing::warn!("[Listener] Timeout global de la conexión entrante con {}. Cerrando.", addr);
                        }
                    }
                });
            }
            _ = shutdown_rx.recv() => {
                tracing::info!("[Listener] Señal de apagado recibida, dejando de aceptar conexiones.");
                break;
            }
        }
    }
}

/// Modo escucha ("listener"): el nodo solo escucha conexiones P2P entrantes
/// en el puerto 8333, sirve GET /health en loopback y se anuncia a nodos
/// entrantes aleatorios. No ejecuta migraciones, crawler, caché de
/// estadísticas, limpieza de la BBDD, enriquecimiento de IP, actualizaciones
/// de GeoIP, snapshots ni la API pública.
async fn run_listener_mode(db: Arc<crate::db::Database>) -> anyhow::Result<()> {
    let (shutdown_tx, _) = broadcast::channel(1);

    let announce_raw = env::var("CRAWLY_ANNOUNCE").unwrap_or_default();
    let announce = if announce_raw.trim().is_empty() {
        "ninguno".to_string()
    } else {
        announce_raw.trim().to_string()
    };
    tracing::info!(
        "[Modo escucha] vantage={}, anuncio={}",
        crate::inbound::vantage(),
        announce
    );

    // API mínima: solo GET /health, atada a loopback (127.0.0.1:3000).
    let app = Router::new()
        .route("/health", get(health_check))
        .layer(axum::Extension(db.clone()));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .context("Fallo al hacer bind del servidor de /health en 127.0.0.1:3000")?;
    tracing::info!(
        "Servidor de salud (solo loopback) escuchando en 127.0.0.1:3000"
    );
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("Fallo en el servidor web: {}", e);
        }
    });

    // Escucha pasiva en el puerto 8333 sin escribir en bnetwork.
    let db_clone_listener = db.clone();
    let shutdown_rx_listener = shutdown_tx.subscribe();
    tokio::spawn(async move {
        run_listener_task(
            crate::db::Database(db_clone_listener.0.clone()),
            shutdown_rx_listener,
            true,
        )
        .await;
    });

    // Anunciante saliente: cada 30 s se anuncia a un nodo entrante al azar.
    let db_clone_announce = db.clone();
    tokio::spawn(async move {
        run_announcer_task(crate::db::Database(db_clone_announce.0.clone())).await;
    });

    // Reintento de los pares entrantes pendientes de escribir en la BBDD.
    let db_clone_flush = db.clone();
    tokio::spawn(async move {
        run_inbound_flush_task(crate::db::Database(db_clone_flush.0.clone())).await;
    });

    // Vigilancia de bloques (propagación) también desde este punto de vista.
    tokio::spawn(crate::watch::run_watch_task(crate::db::Database(db.0.clone()), watch_peers_from_env()));

    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("Recibida señal de terminación (Ctrl+C)"),
        Err(err) => tracing::error!("Error escuchando señal de terminación: {}", err),
    }

    let _ = shutdown_tx.send(());

    tokio::time::sleep(Duration::from_secs(2)).await;
    tracing::info!("Apagado completado.");

    Ok(())
}

/// Anunciante saliente del modo escucha: cada 30 s elige un nodo entrante
/// IPv4/IPv6 aleatorio de bnetwork y se le anuncia (p2p::announce_to decide
/// si toca anunciarse según CRAWLY_ANNOUNCE y la moderación horaria). Los
/// fallos se registran en nivel debug y se ignoran.
async fn run_announcer_task(db: db::Database) {
    let mut interval = tokio::time::interval(Duration::from_secs(30));
    // El primer tick de un interval es inmediato; el primer anuncio se
    // hace 30 s después de arrancar.
    interval.tick().await;
    loop {
        interval.tick().await;

        let target: Result<Option<(String, Option<i32>)>, sqlx::Error> = sqlx::query_as(
            "SELECT address, port FROM bnetwork \
             WHERE incoming = TRUE AND type IN ('ipv4','ipv6') \
             ORDER BY random() LIMIT 1",
        )
        .fetch_optional(&db.0)
        .await;

        let (address, port) = match target {
            Ok(Some((address, Some(port)))) => (address, port),
            Ok(_) => continue,
            Err(e) => {
                tracing::debug!("[Anuncio] Fallo al elegir un nodo para anunciar: {}", e);
                continue;
            }
        };

        // IpAddr + puerto: "ip:puerto" sin corchetes no sirve para IPv6.
        let Ok(ip) = address.parse::<std::net::IpAddr>() else {
            continue;
        };
        let Ok(port) = <u16 as std::convert::TryFrom<i32>>::try_from(port) else {
            continue;
        };
        let socket_addr = std::net::SocketAddr::new(ip, port);
        if let Err(e) = p2p::announce_to(socket_addr).await {
            tracing::debug!("[Anuncio] Fallo al anunciar a {}: {}", socket_addr, e);
        }
    }
}

/// Reintenta cada 60 s los registros de pares entrantes que quedaron
/// pendientes en la cola de inbound.rs (la BBDD falló al registrarlos).
/// CRAWLY_WATCH_PEERS: nº de conexiones de vigilancia de bloques (0 = desactivado).
fn watch_peers_from_env() -> usize {
    match env::var("CRAWLY_WATCH_PEERS") {
        Err(_) => 0,
        Ok(v) if v.trim().is_empty() => 0,
        Ok(v) => v.trim().parse().unwrap_or_else(|_| {
            tracing::warn!("CRAWLY_WATCH_PEERS no válido ({:?}): vigilancia de bloques desactivada", v);
            0
        }),
    }
}

async fn run_inbound_flush_task(db: db::Database) {
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    loop {
        interval.tick().await;
        crate::inbound::flush_queue(&db).await;
    }
}

/// Cada 120 s comprueba (a través de Tor, con la API de mempool.space) si la
/// dirección de donación actual sin usar ha recibido fondos. Si ha recibido
/// alguno, la marca como usada y genera la siguiente dirección de la cuenta.
async fn run_donation_rotation_task(db: db::Database, xpub: bitcoin::bip32::Xpub) {
    // Un único cliente para toda la tarea, con el proxy SOCKS5 de Tor.
    let proxy = match reqwest::Proxy::all(format!(
        "socks5h://{}",
        crate::p2p::tor_proxy_addr()
    )) {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("[Donaciones] No se pudo configurar el proxy de Tor: {}", e);
            return;
        }
    };
    let client = match reqwest::Client::builder()
        .proxy(proxy)
        .timeout(Duration::from_secs(60))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("[Donaciones] No se pudo crear el cliente HTTP: {}", e);
            return;
        }
    };
    // APIs tipo Esplora, en orden. mempool.space por su .onion oficial (su web
    // normal no responde a las salidas de Tor) y blockstream.info de respaldo.
    let bases: Vec<String> = env::var("CRAWLY_DONATE_CHECK_URL")
        .unwrap_or_else(|_| {
            "http://mempoolhqx4isw62xs7abwphsq7ldayuidyx2v2oethdhhj6mlo2r6ad.onion/api,https://blockstream.info/api"
                .to_string()
        })
        .split(',')
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let mut interval = tokio::time::interval(Duration::from_secs(120));
    // Los avisos de error se limitan a uno por hora; se sigue intentando.
    let mut last_warn: Option<Instant> = None;
    loop {
        interval.tick().await;
        if let Err(e) = check_donation_rotation(&client, &db, &xpub, &bases).await {
            if last_warn.map_or(true, |t| t.elapsed().as_secs() >= 3600) {
                tracing::warn!(
                    "[Donaciones] Error al comprobar la dirección de donación: {}",
                    e
                );
                last_warn = Some(Instant::now());
            }
        }
    }
}

/// Comprueba una vez si la dirección de donación actual tiene transacciones;
/// si las tiene, la marca como usada y genera la siguiente.
async fn check_donation_rotation(
    client: &reqwest::Client,
    db: &db::Database,
    xpub: &bitcoin::bip32::Xpub,
    bases: &[String],
) -> anyhow::Result<()> {
    // La dirección actual (se genera si no existe ninguna).
    let mut current = db.current_donation_address().await?;
    if current.is_none() {
        donate::ensure_current(db, xpub).await?;
        current = db.current_donation_address().await?;
    }
    let (idx, address) = match current {
        Some(pair) => pair,
        None => return Ok(()), // No se pudo generar; se reintenta en el próximo ciclo.
    };

    // Primera API que responda; si fallan todas, se devuelve el último error.
    let mut found: Option<(&str, serde_json::Value)> = None;
    let mut last_err = anyhow::anyhow!("no hay APIs configuradas");
    for b in bases {
        let r = async {
            let v: serde_json::Value = client
                .get(format!("{}/address/{}", b, address))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            anyhow::Ok(v)
        }
        .await;
        match r {
            Ok(v) => {
                found = Some((b.as_str(), v));
                break;
            }
            Err(e) => last_err = e,
        }
    }
    let (base, json) = match found {
        Some(f) => f,
        None => return Err(last_err),
    };
    if donate::has_transactions(&json) != Some(true) {
        return Ok(());
    }

    // La dirección se ha usado: se recupera el txid de la primera transacción
    // (si falla la consulta se registra sin txid) y se genera la siguiente.
    let txid: Option<String> = async {
        let resp = client
            .get(format!("{}/address/{}/txs", base, address))
            .send()
            .await
            .ok()?;
        let v: serde_json::Value = resp.json().await.ok()?;
        let first = v.as_array()?.first()?;
        first.get("txid")?.as_str().map(String::from)
    }
    .await;

    db.mark_donation_used(idx, txid.as_deref()).await?;
    donate::ensure_current(db, xpub).await?;
    tracing::info!(
        "[Donaciones] Dirección {} usada; nueva dirección {}",
        idx,
        idx + 1
    );
    Ok(())
}

/// Detector de cortes de red de Crawly: si una red acumula muchos fallos
/// seguidos sin ningún éxito (p. ej. el Tor del servidor caído), el problema
/// es nuestro y no de los nodos. Mientras dura, los fallos de esa red no se
/// cuentan (ni podan nodos) y se abre un hueco en data_gaps.
struct OutageBreaker {
    consecutive_failures: std::collections::HashMap<&'static str, u32>,
    /// Último éxito de cada red (o la primera vez que se vio la red).
    last_success: std::collections::HashMap<&'static str, std::time::Instant>,
    active: std::collections::HashSet<&'static str>,
}

impl OutageBreaker {
    fn new() -> Self {
        Self {
            consecutive_failures: std::collections::HashMap::new(),
            last_success: std::collections::HashMap::new(),
            active: std::collections::HashSet::new(),
        }
    }

    /// Red de una dirección "host:puerto".
    fn network_of(addr: &str) -> &'static str {
        if addr.contains(".onion") {
            "onion"
        } else if addr.contains(".i2p") {
            "i2p"
        } else {
            "clearnet"
        }
    }

    /// Fallos seguidos sin éxito a partir de los cuales se considera corte.
    /// Clearnet tiene muchas direcciones muertas: umbral más alto.
    fn threshold(network: &str) -> u32 {
        if network == "clearnet" {
            400
        } else {
            150
        }
    }

    /// Anota un éxito; devuelve true si cierra un corte.
    fn success(&mut self, network: &'static str) -> bool {
        self.success_at(network, std::time::Instant::now())
    }

    fn success_at(&mut self, network: &'static str, now: std::time::Instant) -> bool {
        self.consecutive_failures.insert(network, 0);
        self.last_success.insert(network, now);
        self.active.remove(network)
    }

    /// Tiempo mínimo sin ningún éxito para hablar de corte. Con 100 nodos en
    /// paralelo y muchas direcciones muertas, 400 fallos seguidos pueden
    /// juntarse en menos de un minuto sin que pase nada (falsos cortes de
    /// 10-120 s en dic. 2026).
    const MIN_SILENCE: Duration = Duration::from_secs(300);

    /// Anota un fallo; devuelve (en_corte, empieza_ahora).
    fn failure(&mut self, network: &'static str) -> (bool, bool) {
        self.failure_at(network, std::time::Instant::now())
    }

    fn failure_at(&mut self, network: &'static str, now: std::time::Instant) -> (bool, bool) {
        let since = *self.last_success.entry(network).or_insert(now);
        let n = self.consecutive_failures.entry(network).or_insert(0);
        *n += 1;
        if *n >= Self::threshold(network)
            && now.saturating_duration_since(since) >= Self::MIN_SILENCE
            && !self.active.contains(network)
        {
            self.active.insert(network);
            return (true, true);
        }
        (self.active.contains(network), false)
    }
}

async fn run_crawler_task(
    db: db::Database,
    semaphore: Arc<Semaphore>,
    mut shutdown_rx: broadcast::Receiver<()>,
) {
    tracing::info!("[Crawler] Tarea de sondeo activo iniciada.");
    let mut interval = tokio::time::interval(Duration::from_secs(10));
    let mut breaker = OutageBreaker::new();

    loop {
        tokio::select! {
            _ = interval.tick() => {
                match db.get_nodes_to_scan(100).await {
                    Ok(nodes) if !nodes.is_empty() => {
                        let num_nodes = nodes.len();
                        tracing::info!("[Crawler] Lanzando análisis para {} nodos en paralelo.", num_nodes);

                        let mut tasks = Vec::with_capacity(num_nodes);

                        for node in nodes {
                            let db_clone = db.clone();
                            let sem_clone = semaphore.clone();

                            let task_handle = tokio::spawn(async move {
                                let _permit = sem_clone.acquire_owned().await.unwrap();

                                let connection_result = match node {
                                    NodeToScan::Ip(socket_addr) => {
                                        let addr_str = socket_addr.to_string();
                                        match p2p::converse(&db_clone, socket_addr).await {
                                            Ok(_) => Ok(addr_str),
                                            Err(e) => {
                                                tracing::debug!("[Task] La conexión con {} falló: {}", addr_str, e);
                                                Err((addr_str, e))
                                            }
                                        }
                                    },
                                    NodeToScan::Tor { address, port } => {
                                        let full_address = format!("{}:{}", address, port);
                                        match p2p::converse_tor(&db_clone, &address, port).await {
                                            Ok(_) => Ok(full_address),
                                            Err(e) => {
                                                tracing::debug!("[Task] La conexión Tor con {} falló: {}", full_address, e);
                                                Err((full_address, e))
                                            }
                                        }
                                    }
                                    NodeToScan::I2p { address, port } => {
                                        let full_address = format!("{}:{}", address, port);
                                        match p2p::converse_i2p(&db_clone, &address, port).await {
                                            Ok(_) => Ok(full_address),
                                            Err(e) => {
                                                tracing::debug!("[Task] La conexión I2P con {} falló: {}", full_address, e);
                                                Err((full_address, e))
                                            }
                                        }
                                    }
                                };

                                connection_result
                            });

                            tasks.push(task_handle);
                        }

                        tracing::debug!("[Crawler] Esperando que terminen {} tareas...", tasks.len());
                        let results = join_all(tasks).await;
                        tracing::info!("[Crawler] Lote de {} nodos completado.", num_nodes);

                        // Primero los éxitos (cierran un corte), luego los fallos.
                        let mut failures = Vec::new();
                        for result in results {
                            match result {
                                Ok(Ok(addr_str)) => {
                                    let network = OutageBreaker::network_of(&addr_str);
                                    if breaker.success(network) {
                                        tracing::warn!("[Crawler] Fin del corte de red '{}': vuelve a haber conexiones.", network);
                                        if let Err(e) = db.close_data_gap(network).await {
                                            tracing::error!("[Crawler DB] No se pudo cerrar el hueco de '{}': {}", network, e);
                                        }
                                    }
                                }
                                Ok(Err((addr_str, _error))) => failures.push(addr_str),
                                Err(join_err) => {
                                    tracing::error!("[Crawler Task] Fallo al ejecutar la tarea de conexión: {}", join_err);
                                }
                            }
                        }
                        for addr_str in failures {
                            let network = OutageBreaker::network_of(&addr_str);
                            let (outage, starts) = breaker.failure(network);
                            if starts {
                                tracing::warn!(
                                    "[Crawler] Corte de red '{}': {} fallos seguidos sin ningún éxito. No se cuentan fallos ni se podan nodos hasta que vuelva.",
                                    network,
                                    OutageBreaker::threshold(network)
                                );
                                if let Err(e) = db.open_data_gap(network, "Crawly could not reach this network (server-side outage)").await {
                                    tracing::error!("[Crawler DB] No se pudo abrir el hueco de '{}': {}", network, e);
                                }
                            }
                            let res = if outage {
                                db.postpone_attempt(&addr_str).await
                            } else {
                                db.handle_failed_connection(&addr_str).await
                            };
                            if let Err(db_err) = res {
                                tracing::error!("[Crawler DB] Fallo de BBDD (failure) {}: {}", addr_str, db_err);
                            }
                        }
                    }
                    Ok(_) => {
                        tracing::info!("[Crawler] No hay nodos disponibles. Esperando próximo ciclo.");
                    }
                    Err(e) => {
                        tracing::error!("[Crawler] Fallo al obtener nodos de la BBDD: {}", e);
                    }
                }
            }
            _ = shutdown_rx.recv() => {
                tracing::info!("[Crawler] Señal de apagado recibida, terminando...");
                break;
            }
        }
    }
}

async fn take_hourly_snapshot(db: db::Database) -> Result<()> {
    let now = chrono::Utc::now();

    let (total_res, incoming_res, archive_res, ipv4_res, ipv6_res, onion_res, top_software_res, snapshot_data_res): (
        _,
        _,
        _,
        _,
        _,
        _,
        Result<Vec<db::SoftwareCount>, _>,
        Result<serde_json::Value, _>,
    ) = tokio::join!(
        db.get_total_nodes_count(),
        db.get_incoming_nodes_count(),
        db.get_archive_nodes_count(),
        db.get_ipv4_nodes_count(),
        db.get_ipv6_nodes_count(),
        db.get_tor_nodes_count(),
        db.get_top_software_stats(),
        db.get_network_snapshot_data()
    );

    let top_software_json = match top_software_res {
        Ok(stats) => json!(stats),
        Err(e) => {
            tracing::error!(
                "[Snapshot] Fallo al obtener top software stats: {:?}. Usando null.",
                e
            );
            serde_json::Value::Null
        }
    };

    sqlx::query!(
        r#"
        INSERT INTO hourly_stats (
            snapshot_time, total_nodes, incoming_nodes, archive_nodes,
            ipv4_nodes, ipv6_nodes, onion_nodes,
            top_software 
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8) 
        ON CONFLICT (snapshot_time) DO NOTHING
        "#,
        now,
        total_res.unwrap_or(0),
        incoming_res.unwrap_or(0),
        archive_res.unwrap_or(0),
        ipv4_res.unwrap_or(0),
        ipv6_res.unwrap_or(0),
        onion_res.unwrap_or(0),
        top_software_json
    )
    .execute(&db.0)
    .await?;

    // Snapshot completo de la red en network_snapshots. Si su construcción
    // falla se registra y se omite, sin afectar a hourly_stats.
    match snapshot_data_res {
        Ok(data) => {
            sqlx::query(
                r#"
                INSERT INTO network_snapshots (snapshot_time, data)
                VALUES ($1, $2)
                ON CONFLICT (snapshot_time) DO NOTHING
                "#,
            )
            .bind(now)
            .bind(&data)
            .execute(&db.0)
            .await?;
        }
        Err(e) => {
            tracing::error!(
                "[Snapshot] Fallo al construir la instantánea de la red: {:?}. Se omite.",
                e
            );
        }
    }

    tracing::info!(
        "[Snapshot] Instantánea horaria guardada correctamente (hourly_stats + network_snapshots)."
    );
    Ok(())
}

#[derive(Deserialize)]
struct PaginationParams {
    page: Option<i64>,
    limit: Option<i64>,
    // Cursor de paginación estable: timestamp RFC 3339 (nodos con
    // scanned < before), alterna con el modo clásico page/offset.
    before: Option<String>,
}

/// Parsea el parámetro `before` como timestamp RFC 3339 en UTC. `None` si no
/// es válido; el manejador responde 400.
fn parse_before_param(raw: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc))
}

async fn get_recent_nodes_api(
    Query(params): Query<PaginationParams>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;

    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    // Modo cursor: paginación estable por scanned DESC sin OFFSET; ignora
    // `page`. Si `before` no es un RFC 3339 válido, 400 Bad Request.
    if let Some(raw) = &params.before {
        let before = match parse_before_param(raw) {
            Some(dt) => dt,
            None => {
                return (
                    axum::http::StatusCode::BAD_REQUEST,
                    "Parámetro 'before' no válido: se esperaba un timestamp RFC 3339",
                )
                    .into_response();
            }
        };
        let nodes = db
            .get_recent_nodes(limit, 0, Some(before))
            .await
            .unwrap_or_default();
        return Json(nodes).into_response();
    }
    // Modo clásico por página: evita desbordar el cálculo y los OFFSET
    // enormes.
    let page = params.page.unwrap_or(1).clamp(1, 1000);
    let offset = (page - 1) * limit;

    let nodes = db
        .get_recent_nodes(limit, offset, None)
        .await
        .unwrap_or_default();
    Json(nodes).into_response()
}

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
}

async fn search_nodes_api(
    Query(params): Query<SearchParams>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> Json<Vec<db::NodeInfo>> {
    let query = params.q.unwrap_or_default();
    let query = query.trim();
    // Un texto largo hace la consulta ILIKE muy cara (denegación de servicio):
    // ninguna dirección ni versión de software pasa de 100 caracteres.
    if query.is_empty() || query.chars().count() > 100 {
        return Json(vec![]);
    }
    let nodes = db.search_nodes(&query).await.unwrap_or_default();
    Json(nodes)
}

async fn get_incoming_stats_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.incoming_stats.load_full()),
    )
}

async fn get_countries_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.country_stats.load_full()),
    )
}

async fn get_providers_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.provider_stats.load_full()),
    )
}

async fn get_health_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.health_stats.load_full()),
    )
}

/// Combina el payload cacheado de /api/stats/health con los conteos extra de
/// /api/v2/features: añade `network_limited` dentro de `services` y un
/// contador `relay_false` de nivel superior, sin modificar el valor de salud
/// cacheado. Función pura: no consulta la caché ni la BBDD.
fn merge_features_payload(
    health: &serde_json::Value,
    extra: &serde_json::Value,
) -> serde_json::Value {
    let network_limited = extra
        .get("network_limited")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);
    let relay_false = extra
        .get("relay_false")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);

    let mut payload = if health.is_object() {
        health.clone()
    } else {
        json!({})
    };
    let map = payload
        .as_object_mut()
        .expect("el payload de features siempre es un objeto");
    let services = map
        .entry("services".to_string())
        .or_insert_with(|| json!({}));
    if let Some(services) = services.as_object_mut() {
        services.insert("network_limited".to_string(), json!(network_limited));
    }
    map.insert("relay_false".to_string(), json!(relay_false));
    payload
}

/// /api/v2/features: los mismos datos que /api/stats/health reutilizando el
/// valor cacheado (sin duplicar el SQL de salud) más dos conteos extra:
/// `services.network_limited` y `relay_false` (nodos entrantes que
/// anunciaron `relay = false`, nodos solo de bloques).
async fn get_features_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    let payload = merge_features_payload(
        &cache.health_stats.load_full(),
        &cache.features_extra.load_full(),
    );
    (axum::http::StatusCode::OK, Json(payload))
}

async fn get_software_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.software_stats.load_full()),
    )
}

async fn get_decentralization_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.decentralization_stats.load_full()),
    )
}

async fn get_clusters_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.cluster_stats.load_full()),
    )
}

/// Resumen de la red para /api/v2/summary: sirve el valor cacheado
/// (StatsCache, refrescado cada 60 s). Con datos insuficientes devuelve
/// ceros y nulos, nunca un error.
async fn get_summary_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.summary_stats.load_full()),
    )
}

/// Estimación de nodos no escuchantes para /api/v2/nonlistening: sirve el
/// valor cacheado (StatsCache, refrescado cada 60 s). Con datos insuficientes
/// devuelve ceros, nunca un error.
async fn get_nonlistening_v2_api(
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
) -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(cache.nonlistening_stats.load_full()),
    )
}

/// Estadísticas de eventos de direcciones para /api/v2/events/stats: se
/// calculan bajo demanda sobre `address_events` (barato gracias al índice
/// sobre `at`). Con la tabla vacía devuelve ceros, nunca un error.
async fn get_events_stats_v2_api(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    match db.get_event_stats().await {
        Ok(stats) => (axum::http::StatusCode::OK, Json(stats)),
        Err(e) => {
            tracing::error!(
                "Fallo al obtener las estadísticas de eventos: {:?}",
                e
            );
            (
                axum::http::StatusCode::OK,
                Json(db::EventStats::default()),
            )
        }
    }
}

/// Detalle de un nodo para /api/v2/node/:address: los mismos campos que
/// /api/node más el cliente y la versión del user agent, el uptime
/// registrado, el primer y último avistamiento, el clúster al que pertenece
/// (si aparece en la caché de clústeres) y si su ASN es de hosting.
async fn find_node_v2_api(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
    axum::Extension(cache): axum::Extension<Arc<StatsCache>>,
    Path(address): Path<String>,
) -> impl axum::response::IntoResponse {
    let address = normalize_node_address(&address);

    // Último contacto entrante (también para direcciones que no escuchan y
    // por eso no están en bnetwork).
    let last_inbound = match db.find_last_inbound(&address).await {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("Fallo al buscar el contacto entrante de {}: {:?}", address, e);
            None
        }
    };

    let node = match db.find_node_by_address(&address).await {
        Ok(Some(node)) => node,
        Ok(None) => {
            // Se mantiene el 404 (clientes antiguos) y se añade el contacto
            // entrante si lo hay.
            return (
                axum::http::StatusCode::NOT_FOUND,
                Json(json!({ "error": "not found", "last_inbound": last_inbound })),
            );
        }
        Err(e) => {
            tracing::error!(
                "Fallo al buscar el nodo {} en /api/v2/node: {:?}",
                address,
                e
            );
            return (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "internal error" })),
            );
        }
    };

    let mut payload =
        serde_json::to_value(&node).expect("El detalle del nodo siempre se serializa");

    let parsed = common::parse_user_agent(node.soft.as_deref().unwrap_or(""));
    payload["client"] = json!(parsed.client);
    payload["version"] = json!(parsed.version);

    payload["first_seen"] = json!(node.added);
    payload["last_seen"] = json!(node.detected);

    let uptime = match db.get_node_uptime(&address).await {
        Ok(uptime) => {
            serde_json::to_value(uptime).expect("El uptime del nodo siempre se serializa")
        }
        Err(e) => {
            tracing::warn!("Fallo al obtener el uptime de {}: {:?}", address, e);
            json!({
                "uptime_24h": null,
                "uptime_7d": null,
                "uptime_30d": null,
                "checks_30d": 0,
                "daily": []
            })
        }
    };
    payload["uptime"] = uptime;

    payload["cluster"] = node_cluster_from_cache(&cache.cluster_stats.load_full(), &node.address);
    payload["last_inbound"] = json!(last_inbound);

    payload["hosting"] = json!(node
        .asn
        .as_deref()
        .map(common::is_hosting_asn)
        .unwrap_or(false));

    (axum::http::StatusCode::OK, Json(payload))
}

/// Busca en el payload cacheado de /api/v2/clusters el clúster cuyo prefijo
/// corresponde a `address`; devuelve `{"prefix": ..., "nodes": n}` si existe
/// y `null` si el nodo no pertenece a ningún clúster cacheado.
fn node_cluster_from_cache(cache: &serde_json::Value, address: &str) -> serde_json::Value {
    let Some(prefix) = db::cluster_key(address) else {
        return serde_json::Value::Null;
    };
    let found = cache
        .get("clusters")
        .and_then(serde_json::Value::as_array)
        .and_then(|clusters| {
            clusters.iter().find(|cluster| {
                cluster.get("prefix").and_then(serde_json::Value::as_str)
                    == Some(prefix.as_str())
            })
        });
    match found {
        Some(cluster) => json!({
            "prefix": prefix,
            "nodes": cluster.get("nodes"),
        }),
        None => serde_json::Value::Null,
    }
}

#[derive(Deserialize)]
struct HistoryV2Params {
    metric: Option<String>,
    range: Option<String>,
    share: Option<bool>,
}

/// Historial de una métrica de red construido a partir de
/// `network_snapshots`, submuestreado a un máximo de 200 puntos.
async fn get_history_v2_api(
    Query(params): Query<HistoryV2Params>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    let metric = params.metric.unwrap_or_default();
    if !common::is_valid_history_metric(&metric) {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(json!({ "error": "unknown metric" })),
        );
    }

    let requested = params.range.as_deref().unwrap_or("7d");
    let range = match requested {
        "24h" | "7d" | "30d" | "90d" | "1y" | "all" => requested.to_string(),
        _ => "7d".to_string(),
    };

    let now = chrono::Utc::now();
    let since = match range.as_str() {
        "24h" => now - chrono::Duration::hours(24),
        "30d" => now - chrono::Duration::days(30),
        "90d" => now - chrono::Duration::days(90),
        "1y" => now - chrono::Duration::days(365),
        "all" => chrono::DateTime::from_timestamp(0, 0)
            .expect("el epoch 0 es una marca de tiempo válida"),
        _ => now - chrono::Duration::days(7),
    };

    let snapshots = match db.get_snapshots(since).await {
        Ok(snapshots) => snapshots,
        Err(e) => {
            tracing::error!("Fallo al obtener el historial de snapshots: {:?}", e);
            return (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "metric": metric, "range": range, "points": [] })),
            );
        }
    };

    // Huecos de datos causados por Crawly que afectan a esta serie.
    let gaps: Vec<_> = match db.get_data_gaps(since).await {
        Ok(gaps) => gaps
            .into_iter()
            .filter(|(network, _, _, _)| common::metric_affected_by_gap(&metric, network))
            .collect(),
        Err(e) => {
            tracing::warn!("Fallo al leer los huecos de datos: {:?}", e);
            Vec::new()
        }
    };
    let in_gap = |time: &chrono::DateTime<chrono::Utc>| {
        gaps.iter()
            .any(|(_, start, end, _)| time >= start && end.map_or(true, |end| *time <= end))
    };

    let share = params.share.unwrap_or(false);
    let indices = common::downsample_indices(snapshots.len(), 200);
    let points: Vec<serde_json::Value> = indices
        .iter()
        .map(|&index| {
            let (time, data) = &snapshots[index];
            let mut value = if in_gap(time) { None } else { common::metric_value(data, &metric) };
            if share {
                value = value.map(|value| {
                    let reachable = data
                        .get("reachable")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.0);
                    if reachable > 0.0 {
                        ((value / reachable) * 1000.0).round() / 10.0
                    } else {
                        0.0
                    }
                });
            }
            json!({ "t": time.to_rfc3339(), "v": value })
        })
        .collect();

    (
        axum::http::StatusCode::OK,
        Json(json!({
            "metric": metric,
            "range": range,
            "points": points,
            "gaps": gaps
                .iter()
                .map(|(network, start, end, reason)| json!({
                    "network": network,
                    "start": start.to_rfc3339(),
                    "end": end.map(|end| end.to_rfc3339()),
                    "reason": reason
                }))
                .collect::<Vec<_>>()
        })),
    )
}

/// Escapa un campo CSV según la RFC 4180: los campos con comas, comillas o
/// saltos de línea se entrecomillan y las comillas internas se duplican.
fn escape_csv_field(field: &str) -> String {
    // Un campo que empieza por = + - @ tabulador o retorno se interpretaría
    // como fórmula al abrir el CSV en una hoja de cálculo: se antepone '.
    let field = if field.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{}", field)
    } else {
        field.to_string()
    };
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field
    }
}

#[cfg(test)]
mod csv_tests {
    use super::escape_csv_field;

    #[test]
    fn csv_neutraliza_formulas() {
        assert_eq!(escape_csv_field("/Satoshi:28.0.0/"), "/Satoshi:28.0.0/");
        assert_eq!(escape_csv_field("=cmd|'/c calc'!A0"), "'=cmd|'/c calc'!A0");
        assert_eq!(escape_csv_field("+1"), "'+1");
        assert_eq!(escape_csv_field("@x,y"), "\"'@x,y\"");
        assert_eq!(escape_csv_field("a\"b"), "\"a\"\"b\"");
    }
}

/// Respuesta de descarga con las cabeceras comunes de un CSV adjunto.
fn csv_download_response(body: axum::body::Bytes) -> impl axum::response::IntoResponse {
    let filename = format!(
        "crawly-nodes-{}.csv",
        chrono::Utc::now().format("%Y%m%d")
    );
    (
        [
            (
                axum::http::header::CONTENT_TYPE,
                "text/csv; charset=utf-8".to_string(),
            ),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", filename),
            ),
        ],
        body,
    )
}

/// Export CSV público de los nodos alcanzables (`incoming = TRUE`) en
/// /api/v2/export/nodes.csv. El cuerpo generado se cachea durante 10
/// minutos; si la BBDD falla se devuelve un CSV solo con la cabecera.
async fn export_nodes_csv_api(
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
    axum::Extension(export_cache): axum::Extension<Arc<ExportCache>>,
) -> impl axum::response::IntoResponse {
    if let Some((generated_at, cached)) = export_cache.nodes_csv.load_full().as_ref() {
        if generated_at.elapsed() < Duration::from_secs(10 * 60) {
            return csv_download_response(cached.clone());
        }
    }

    let nodes = match db.get_export_nodes().await {
        Ok(nodes) => nodes,
        Err(e) => {
            tracing::error!("Fallo al obtener los nodos para el export CSV: {:?}", e);
            Vec::new()
        }
    };

    let mut csv = String::with_capacity(128 + nodes.len() * 128);
    csv.push_str("address,port,network,client,version,protocol_version,services,start_height,country,asn,isp,first_seen,last_seen\n");

    for node in &nodes {
        let parsed = common::parse_user_agent(node.soft.as_deref().unwrap_or(""));
        let services = db::parse_service_flags(node.services.as_deref()).join("|");
        let fields = [
            node.address.clone(),
            node.port.map(|port| port.to_string()).unwrap_or_default(),
            node.node_type.clone().unwrap_or_default(),
            parsed.client,
            parsed.version,
            node.protocol_version
                .map(|version| version.to_string())
                .unwrap_or_default(),
            services,
            node.start_height
                .map(|height| height.to_string())
                .unwrap_or_default(),
            node.country.clone().unwrap_or_default(),
            node.asn.clone().unwrap_or_default(),
            node.isp.clone().unwrap_or_default(),
            node.added
                .map(|added| added.to_rfc3339())
                .unwrap_or_default(),
            node.detected
                .map(|detected| detected.to_rfc3339())
                .unwrap_or_default(),
        ];
        csv.push_str(
            &fields
                .iter()
                .map(|field| escape_csv_field(field))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }

    let body = axum::body::Bytes::from(csv);
    export_cache
        .nodes_csv
        .store(Arc::new(Some((Instant::now(), body.clone()))));

    csv_download_response(body)
}

/// Export JSON de los snapshots de red en /api/v2/export/snapshots.json:
/// los mismos rangos que /api/v2/history (máximo 1 año) pero sin
/// submuestrear, como `[{"t": .., "data": {..}}, ..]`.
/// Caché del export de snapshots: 10 minutos por rango, y una sola
/// reconstrucción a la vez (el rango de un año es la consulta más cara).
static SNAPSHOTS_EXPORT_CACHE: std::sync::OnceLock<
    tokio::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, axum::body::Bytes)>>,
> = std::sync::OnceLock::new();
const SNAPSHOTS_EXPORT_TTL: std::time::Duration = std::time::Duration::from_secs(600);

async fn export_snapshots_json_api(
    Query(params): Query<ExportSnapshotsParams>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;

    let requested = params.range.as_deref().unwrap_or("30d");
    let range = match requested {
        "24h" | "7d" | "30d" | "90d" | "1y" => requested.to_string(),
        _ => "30d".to_string(),
    };

    let json_response = |body: axum::body::Bytes| {
        (
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            body,
        )
            .into_response()
    };

    let cache = SNAPSHOTS_EXPORT_CACHE
        .get_or_init(|| tokio::sync::Mutex::new(std::collections::HashMap::new()));
    let mut cache = cache.lock().await;
    if let Some((built, body)) = cache.get(&range) {
        if built.elapsed() < SNAPSHOTS_EXPORT_TTL {
            return json_response(body.clone());
        }
    }

    let now = chrono::Utc::now();
    let since = match range.as_str() {
        "24h" => now - chrono::Duration::hours(24),
        "30d" => now - chrono::Duration::days(30),
        "90d" => now - chrono::Duration::days(90),
        "1y" => now - chrono::Duration::days(365),
        _ => now - chrono::Duration::days(7),
    };

    let snapshots = match db.get_snapshots(since).await {
        Ok(snapshots) => snapshots,
        Err(e) => {
            tracing::error!(
                "Fallo al obtener los snapshots para el export JSON: {:?}",
                e
            );
            return Json(json!([])).into_response();
        }
    };

    // Cada foto horaria ocupa ~10 KB: en rangos largos se exporta una de cada
    // 6 horas (90d) o una al día (1y) para acotar el tamaño de la respuesta.
    let step = match range.as_str() {
        "90d" => 6,
        "1y" => 24,
        _ => 1,
    };
    let points: Vec<serde_json::Value> = snapshots
        .iter()
        .step_by(step)
        .map(|(time, data)| json!({ "t": time.to_rfc3339(), "data": data }))
        .collect();

    let body = match serde_json::to_vec(&points) {
        Ok(v) => axum::body::Bytes::from(v),
        Err(e) => {
            tracing::error!("Fallo al serializar el export de snapshots: {:?}", e);
            return Json(json!([])).into_response();
        }
    };
    cache.insert(range, (std::time::Instant::now(), body.clone()));
    json_response(body)
}

#[derive(Deserialize)]
struct ExportSnapshotsParams {
    range: Option<String>,
}

#[derive(Deserialize)]
struct HistoryParams {
    range: Option<String>,
}

async fn get_historical_stats(
    Query(params): Query<HistoryParams>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    let range = params.range.unwrap_or_else(|| "24h".to_string());
    match db.get_historical_stats_by_range(&range).await {
        Ok(stats) => (axum::http::StatusCode::OK, Json(stats)),
        Err(e) => {
            tracing::error!("Fallo al obtener estadísticas históricas: {:?}", e);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(vec![]))
        }
    }
}

async fn get_software_history(
    Query(params): Query<HistoryParams>,
    axum::Extension(db): axum::Extension<Arc<db::Database>>,
) -> impl axum::response::IntoResponse {
    let range = params.range.unwrap_or_else(|| "24h".to_string());
    match db.get_software_history_by_range(&range).await {
        Ok(stats) => (axum::http::StatusCode::OK, Json(stats)),
        Err(e) => {
            tracing::error!("Fallo al obtener historial de software: {:?}", e);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "timestamps": [],
                "software": []
            })))
        }
    }
}

/// Limitador de /api/v2/check: `probe::CHECKS_PER_HOUR` comprobaciones por
/// hora y por IP cliente.
static CHECK_RATE_LIMITER: OnceLock<probe::RateLimiter> = OnceLock::new();

fn check_rate_limiter() -> &'static probe::RateLimiter {
    CHECK_RATE_LIMITER.get_or_init(|| {
        probe::RateLimiter::new(probe::CHECKS_PER_HOUR, Duration::from_secs(3600))
    })
}

#[derive(Deserialize)]
struct CheckParams {
    address: Option<String>,
    port: Option<String>,
}

/// Comprobación de alcanzabilidad en vivo ("check your node"), al estilo del
/// viejo Bitnodes. No toca la base de datos: sondea el nodo directamente por
/// P2P y reporta si contestó el handshake 'version'.
async fn check_node_api(
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: axum::http::HeaderMap,
    Query(params): Query<CheckParams>,
) -> impl axum::response::IntoResponse {
    let invalid_address = || {
        (
            axum::http::StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid address" })),
        )
    };

    let Some(address) = params
        .address
        .as_deref()
        .map(str::trim)
        .filter(|address| !address.is_empty())
    else {
        return invalid_address();
    };
    let port = match params.port.as_deref() {
        None => 8333,
        Some(raw) => match raw.trim().parse::<u16>() {
            Ok(parsed) if parsed >= 1 => parsed,
            _ => return invalid_address(),
        },
    };
    let Some(target) = probe::parse_probe_target(address, port) else {
        return invalid_address();
    };

    let client_ip = check_client_ip(&headers, peer);
    if !check_rate_limiter().allow(client_ip, SystemTime::now()) {
        return (
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "error": "rate limit exceeded" })),
        );
    }

    let Some(_permit) = probe::try_acquire_probe_slot() else {
        return (
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "error": "busy, retry" })),
        );
    };

    let probe_timeout = target.timeout();
    let result = probe::probe(target, probe_timeout).await;

    (
        axum::http::StatusCode::OK,
        Json(json!({
            "address": address,
            "port": port,
            "reachable": result.reachable,
            "latency_ms": result.latency_ms,
            "user_agent": result.user_agent,
            "protocol_version": result.protocol_version,
            "services": result.services,
            "start_height": result.start_height,
            "error": result.error,
            "checked_at": chrono::Utc::now().to_rfc3339(),
        })),
    )
}

/// IP cliente para el limitador de abuso. `X-Forwarded-For` solo se acepta si la conexion viene
/// de un proxy local (loopback, p. ej. `tailscale serve` en pruebas): en produccion la API esta
/// expuesta directamente y cualquiera podria poner la cabecera para saltarse el limite.
/// Las IPv6 se agrupan por /64 (un cliente suele disponer del /64 entero).
fn check_client_ip(headers: &axum::http::HeaderMap, peer: std::net::SocketAddr) -> IpAddr {
    let mut ip = peer.ip();
    if ip.is_loopback() {
        if let Some(first) = headers
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .and_then(|first| first.trim().parse::<IpAddr>().ok())
        {
            ip = first;
        }
    }
    match ip {
        IpAddr::V6(v6) => {
            let s = v6.segments();
            IpAddr::V6(std::net::Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        escape_csv_field, find_mmdb_file, listener_mode_from, merge_features_payload,
        node_cluster_from_cache, normalize_node_address, parse_before_param,
    };
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEMP_DIR_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn unique_temp_dir(name: &str) -> PathBuf {
        let count = TEMP_DIR_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "crawly_test_{}_{}_{}",
            name,
            std::process::id(),
            count
        ));
        std::fs::create_dir_all(&dir).expect("No se pudo crear el directorio temporal");
        dir
    }

    #[test]
    fn find_mmdb_in_subdirectory() {
        // Estructura real del tar.gz de MaxMind: el mmdb vive dentro de un
        // subdirectorio con la fecha de la edición.
        let dir = unique_temp_dir("find_mmdb_subdir");
        let edition_dir = dir.join("GeoLite2-City_20261210");
        std::fs::create_dir_all(&edition_dir).unwrap();
        let mmdb = edition_dir.join("GeoLite2-City.mmdb");
        std::fs::write(&mmdb, b"fake-mmdb").unwrap();

        assert_eq!(
            find_mmdb_file(&dir, "GeoLite2-City.mmdb"),
            Some(mmdb.clone())
        );

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn find_mmdb_accepts_any_mmdb_name() {
        let dir = unique_temp_dir("find_mmdb_any_name");
        let mmdb = dir.join("GeoLite2-ASN.mmdb");
        std::fs::write(&mmdb, b"fake-mmdb").unwrap();

        // Se acepta cualquier archivo .mmdb aunque el nombre no coincida con
        // final_filename.
        assert_eq!(find_mmdb_file(&dir, "GeoLite2-City.mmdb"), Some(mmdb));

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn find_mmdb_ignores_non_mmdb_files() {
        let dir = unique_temp_dir("find_mmdb_no_mmdb");
        std::fs::write(dir.join("README.txt"), b"docs").unwrap();
        let edition_dir = dir.join("GeoLite2-City_20261210");
        std::fs::create_dir_all(&edition_dir).unwrap();
        std::fs::write(edition_dir.join("LICENSE"), b"legal").unwrap();

        assert_eq!(find_mmdb_file(&dir, "GeoLite2-City.mmdb"), None);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn find_mmdb_respects_max_depth() {
        let dir = unique_temp_dir("find_mmdb_depth");
        let deep = dir.join("a").join("b").join("c").join("d");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("GeoLite2-City.mmdb"), b"fake-mmdb").unwrap();

        // A 4 niveles de subdirectorios queda fuera de la profundidad máxima.
        assert_eq!(find_mmdb_file(&dir, "GeoLite2-City.mmdb"), None);

        // A 3 niveles sí se encuentra.
        let shallow = dir.join("a").join("b").join("c");
        let shallow_mmdb = shallow.join("GeoLite2-City.mmdb");
        std::fs::write(&shallow_mmdb, b"fake-mmdb").unwrap();
        assert_eq!(find_mmdb_file(&dir, "GeoLite2-City.mmdb"), Some(shallow_mmdb));

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn normalize_strips_port_with_single_colon() {
        assert_eq!(normalize_node_address("1.2.3.4:8333"), "1.2.3.4");
        assert_eq!(
            normalize_node_address("142.132.208.112:8333"),
            "142.132.208.112"
        );
    }

    #[test]
    fn normalize_strips_bracketed_ipv6_with_port() {
        assert_eq!(normalize_node_address("[2001:db8::1]:8333"), "2001:db8::1");
        assert_eq!(normalize_node_address("[::1]"), "::1");
    }

    #[test]
    fn normalize_keeps_bare_addresses() {
        assert_eq!(normalize_node_address("1.2.3.4"), "1.2.3.4");
        assert_eq!(normalize_node_address("2001:db8::1"), "2001:db8::1");
        assert_eq!(normalize_node_address("::1"), "::1");
    }

    #[test]
    fn cluster_lookup_finds_matching_prefix() {
        let cache = serde_json::json!({
            "clusters": [
                { "prefix": "1.2.3.0/24", "nodes": 7 },
                { "prefix": "2001:db8:1234::/48", "nodes": 5 }
            ]
        });
        assert_eq!(
            node_cluster_from_cache(&cache, "1.2.3.4"),
            serde_json::json!({ "prefix": "1.2.3.0/24", "nodes": 7 })
        );
        assert_eq!(
            node_cluster_from_cache(&cache, "2001:db8:1234::9"),
            serde_json::json!({ "prefix": "2001:db8:1234::/48", "nodes": 5 })
        );
    }

    #[test]
    fn cluster_lookup_returns_null_without_match() {
        let cache = serde_json::json!({
            "clusters": [{ "prefix": "1.2.3.0/24", "nodes": 7 }]
        });
        // Otro /24, addresses no IPv4/IPv6 y caché vacía => null.
        assert_eq!(node_cluster_from_cache(&cache, "1.2.4.4"), serde_json::Value::Null);
        assert_eq!(
            node_cluster_from_cache(&cache, "example.onion"),
            serde_json::Value::Null
        );
        assert_eq!(
            node_cluster_from_cache(&serde_json::json!({ "clusters": [] }), "1.2.3.4"),
            serde_json::Value::Null
        );
    }

    #[test]
    fn csv_escape_leaves_plain_values_untouched() {
        assert_eq!(escape_csv_field("8.8.8.8"), "8.8.8.8");
        assert_eq!(escape_csv_field("Bitcoin Core"), "Bitcoin Core");
        assert_eq!(escape_csv_field(""), "");
        assert_eq!(escape_csv_field("2026-12-15T10:00:00+00:00"), "2026-12-15T10:00:00+00:00");
    }

    #[test]
    fn csv_escape_quotes_commas() {
        assert_eq!(escape_csv_field("a,b"), "\"a,b\"");
    }

    #[test]
    fn csv_escape_doubles_inner_quotes() {
        assert_eq!(escape_csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn csv_escape_quotes_newlines_and_carriage_returns() {
        assert_eq!(escape_csv_field("a\nb"), "\"a\nb\"");
        assert_eq!(escape_csv_field("a\rb"), "\"a\rb\"");
    }

    #[test]
    fn csv_escape_quotes_combined_separators() {
        assert_eq!(escape_csv_field("x,y\n\"z\""), "\"x,y\n\"\"z\"\"\"");
    }

    #[test]
    fn features_merge_adds_counts_and_keeps_health_payload() {
        let health = serde_json::json!({
            "listening_nodes": 10,
            "services": { "full_archive": 5, "pruned": 1 },
            "tip_height": 900000
        });
        let extra = serde_json::json!({ "network_limited": 3, "relay_false": 2 });

        let merged = merge_features_payload(&health, &extra);

        assert_eq!(merged["services"]["network_limited"], json!(3));
        assert_eq!(merged["relay_false"], json!(2));
        // El resto del payload de salud se conserva intacto.
        assert_eq!(merged["listening_nodes"], json!(10));
        assert_eq!(merged["services"]["full_archive"], json!(5));
        assert_eq!(merged["services"]["pruned"], json!(1));
        assert_eq!(merged["tip_height"], json!(900000));
        // El valor de salud original no se modifica.
        assert!(health["services"].get("network_limited").is_none());
        assert!(health.get("relay_false").is_none());
    }

    #[test]
    fn features_merge_tolerates_missing_or_invalid_extra_values() {
        let health = serde_json::json!({ "services": {} });

        let merged = merge_features_payload(&health, &serde_json::json!({}));
        assert_eq!(merged["services"]["network_limited"], json!(0));
        assert_eq!(merged["relay_false"], json!(0));

        let merged = merge_features_payload(
            &health,
            &serde_json::json!({ "network_limited": "no-es-un-numero", "relay_false": null }),
        );
        assert_eq!(merged["services"]["network_limited"], json!(0));
        assert_eq!(merged["relay_false"], json!(0));
    }

    #[test]
    fn features_merge_handles_health_without_services_object() {
        let merged = merge_features_payload(
            &serde_json::json!({ "listening_nodes": 0 }),
            &serde_json::json!({ "network_limited": 1, "relay_false": 2 }),
        );
        assert_eq!(merged["services"], json!({ "network_limited": 1 }));
        assert_eq!(merged["relay_false"], json!(2));
        assert_eq!(merged["listening_nodes"], json!(0));
    }

    #[test]
    fn listener_mode_only_for_listener() {
        assert!(listener_mode_from(Some("listener")));
        assert!(listener_mode_from(Some("LISTENER")));
        assert!(listener_mode_from(Some(" Listener ")));
        assert!(!listener_mode_from(Some("crawler")));
        assert!(!listener_mode_from(Some("")));
        assert!(!listener_mode_from(Some("   ")));
        assert!(!listener_mode_from(None));
    }

    #[test]
    fn parse_before_param_accepts_rfc3339() {
        // Zulu y offsets explícitos se aceptan y se normalizan a UTC.
        let expected = chrono::DateTime::parse_from_rfc3339("2026-12-15T10:30:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert_eq!(parse_before_param("2026-12-15T10:30:00Z"), Some(expected));
        assert_eq!(parse_before_param("2026-12-15T11:30:00+01:00"), Some(expected));
        assert_eq!(parse_before_param("2026-12-15T05:30:00-05:00"), Some(expected));
        // Fracciones de segundo y 'T'/'Z' en minúsculas también son válidos.
        assert!(parse_before_param("2026-12-15t10:30:00.123456789z").is_some());
    }

    #[test]
    fn parse_before_param_rejects_invalid() {
        assert_eq!(parse_before_param(""), None);
        assert_eq!(parse_before_param("no-es-un-fecha"), None);
        assert_eq!(parse_before_param("2026-12-15"), None); // solo fecha
        assert_eq!(parse_before_param("10:30:00"), None); // solo hora
        assert_eq!(parse_before_param("2026-13-40T99:99:99Z"), None); // fecha inválida
    }
}

#[cfg(test)]
mod outage_breaker_tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn rafaga_corta_de_fallos_no_es_corte() {
        let mut b = OutageBreaker::new();
        let t0 = Instant::now();
        b.success_at("clearnet", t0);
        for i in 0..1000 {
            let (outage, starts) = b.failure_at("clearnet", t0 + Duration::from_millis(i * 50));
            assert!(!outage && !starts);
        }
    }

    #[test]
    fn muchos_fallos_y_5_min_sin_exito_es_corte() {
        let mut b = OutageBreaker::new();
        let t0 = Instant::now();
        b.success_at("onion", t0);
        for _ in 0..200 {
            b.failure_at("onion", t0 + Duration::from_secs(10));
        }
        assert!(!b.active.contains("onion"));
        let (outage, starts) = b.failure_at("onion", t0 + Duration::from_secs(301));
        assert!(outage && starts);
        let (outage, starts) = b.failure_at("onion", t0 + Duration::from_secs(302));
        assert!(outage && !starts);
        assert!(b.success_at("onion", t0 + Duration::from_secs(400)));
    }

    #[test]
    fn pocos_fallos_aunque_pase_tiempo_no_es_corte() {
        let mut b = OutageBreaker::new();
        let t0 = Instant::now();
        b.success_at("clearnet", t0);
        for i in 0..399 {
            let (outage, _) = b.failure_at("clearnet", t0 + Duration::from_secs(600 + i));
            assert!(!outage);
        }
    }
}
