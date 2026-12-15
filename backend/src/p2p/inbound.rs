//! Registro de pares entrantes para poder estimar cuántos nodos no están
//! escuchando. Privacidad primero: nunca se guarda la IP en claro de un par
//! entrante, solo un hash diario (sha3_256 con una sal que vive en memoria y
//! se regenera al cambiar la fecha UTC).

use std::collections::HashMap;
use std::convert::TryInto;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use bitcoin::consensus::{deserialize, serialize};
use bitcoin::p2p::message;
use bitcoin::Network;
use chrono::{NaiveDate, Utc};
use rand::Rng;
use sha3::{Digest, Sha3_256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Semaphore;

/// Sal aleatoria de 32 bytes que vive solo en memoria y se regenera cuando
/// cambia la fecha UTC. Nunca se persiste ni se registra.
pub struct DailySalt {
    date: NaiveDate,
    salt: [u8; 32],
}

impl DailySalt {
    fn new() -> Self {
        let mut salt = [0u8; 32];
        rand::rng().fill(&mut salt);
        Self {
            date: Utc::now().date_naive(),
            salt,
        }
    }
}

struct InboundState {
    salt: DailySalt,
    /// Resultado de la comprobación de alcanzabilidad por peer_hash: a lo
    /// sumo se comprueba una vez por peer_hash por día.
    reach_cache: HashMap<String, bool>,
}

static STATE: OnceLock<Mutex<InboundState>> = OnceLock::new();

fn state() -> &'static Mutex<InboundState> {
    STATE.get_or_init(|| {
        Mutex::new(InboundState {
            salt: DailySalt::new(),
            reach_cache: HashMap::new(),
        })
    })
}

/// Sal del día en curso; si la fecha UTC ha cambiado se regenera (y se limpia
/// la caché de alcanzabilidad).
pub fn today_salt() -> [u8; 32] {
    let mut st = state().lock().unwrap();
    let today = Utc::now().date_naive();
    if st.salt.date != today {
        st.salt = DailySalt::new();
        st.reach_cache.clear();
    }
    st.salt.salt
}

fn cached_reachability(peer_hash: &str) -> Option<bool> {
    state().lock().unwrap().reach_cache.get(peer_hash).copied()
}

fn store_reachability(peer_hash: &str, reachable: bool) {
    state()
        .lock()
        .unwrap()
        .reach_cache
        .insert(peer_hash.to_string(), reachable);
}

/// Red a la que pertenece la IP del par. El loopback (127.0.0.1/::1, al que
/// llega el reenvío de servicios ocultos de Tor/I2P) cuenta como 'local'.
pub fn net_for(ip: IpAddr) -> &'static str {
    if ip.is_loopback() {
        "local"
    } else if ip.is_ipv4() {
        "ipv4"
    } else {
        "ipv6"
    }
}

/// Identificador del par para el día en curso: hex(sha3_256(salt || IP))[..32].
/// El loopback devuelve 'local' (solo se cuenta, no se hashea).
pub fn peer_hash_for(ip: IpAddr, salt: &[u8; 32]) -> String {
    if ip.is_loopback() {
        return "local".to_string();
    }
    let bytes = match ip {
        IpAddr::V4(v4) => v4.octets().to_vec(),
        IpAddr::V6(v6) => v6.octets().to_vec(),
    };
    let mut hasher = Sha3_256::new();
    hasher.update(salt);
    hasher.update(&bytes);
    let digest = hasher.finalize();
    hex::encode(&digest[..]).chars().take(32).collect()
}

/// User agents que delatan un crawler de red (búsqueda sin distinguir
/// mayúsculas ni minúsculas).
const CRAWLER_AGENTS: [&str; 7] = [
    "bitnodes",
    "dsn",
    "crawler",
    "spider",
    "probe",
    "bitprojects",
    "coinscope",
];

/// ¿El par parece un crawler? Por user agent conocido, o por comportamiento:
/// pide direcciones (getaddr), nunca envía inventario/tx (inv/tx) y la
/// conexión dura menos de 10 s.
pub fn is_crawler(user_agent: &str, sent_getaddr: bool, sent_inv: bool, duration_s: i32) -> bool {
    let ua = user_agent.to_lowercase();
    if CRAWLER_AGENTS.iter().any(|agent| ua.contains(agent)) {
        return true;
    }
    sent_getaddr && !sent_inv && duration_s < 10
}

/// Máximo de comprobaciones de alcanzabilidad simultáneas.
const MAX_REACHABILITY_CHECKS: usize = 16;
/// Timeout de la comprobación de alcanzabilidad (conexión TCP + handshake).
const REACH_TIMEOUT: Duration = Duration::from_secs(5);
/// Un payload individual mayor que esto se descarta.
const MAX_MESSAGE_BYTES: usize = 1_000_000;
/// Mensajes que se leen mientras se espera el 'version' del par.
const MAX_MESSAGES_PER_PROBE: usize = 8;

static REACH_SEM: OnceLock<Arc<Semaphore>> = OnceLock::new();

/// Intenta un handshake 'version' completo contra ip:8333. Devuelve true si
/// el nodo responde su 'version'.
async fn probe_version_handshake(ip: IpAddr) -> bool {
    let mut stream = match TcpStream::connect((ip, 8333)).await {
        Ok(s) => s,
        Err(_) => return false,
    };

    let version = match crate::p2p::build_version_message(SocketAddr::new(ip, 8333)) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let first_message = message::RawNetworkMessage::new(Network::Bitcoin.magic(), version);
    if stream
        .write_all(serialize(&first_message).as_slice())
        .await
        .is_err()
    {
        return false;
    }

    for _ in 0..MAX_MESSAGES_PER_PROBE {
        let mut header = [0u8; 24];
        if stream.read_exact(&mut header).await.is_err() {
            return false;
        }
        let size_bytes: [u8; 4] = match header[16..20].try_into() {
            Ok(b) => b,
            Err(_) => return false,
        };
        let payload_size = u32::from_le_bytes(size_bytes) as usize;
        if payload_size > MAX_MESSAGE_BYTES {
            return false;
        }
        let mut payload = vec![0u8; payload_size];
        if stream.read_exact(&mut payload).await.is_err() {
            return false;
        }
        let mut full_msg = Vec::with_capacity(24 + payload_size);
        full_msg.extend_from_slice(&header);
        full_msg.extend_from_slice(&payload);
        match deserialize::<message::RawNetworkMessage>(&full_msg) {
            Ok(m) => {
                if matches!(m.payload(), message::NetworkMessage::Version(_)) {
                    return true;
                }
            }
            Err(_) => return false,
        }
    }

    false
}

/// ¿Es alcanzable el par? El loopback se omite (None). Primero se mira si
/// bnetwork ya lo tiene como entrante (cualquier puerto); si no, se prueba un
/// handshake 'version' contra ip:8333 con timeout de 5 s, a lo sumo una vez
/// por peer_hash por día. La IP en claro solo vive en memoria durante la
/// comprobación.
async fn check_reachability(
    db: &crate::db::Database,
    peer_hash: &str,
    ip: IpAddr,
) -> Option<bool> {
    if ip.is_loopback() {
        return None;
    }

    let known_incoming = match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM bnetwork WHERE incoming = TRUE AND address = $1)",
    )
    .bind(ip.to_string())
    .fetch_one(&db.0)
    .await
    {
        Ok(true) => true,
        Ok(false) => false,
        Err(e) => {
            tracing::warn!(
                target: "p2p",
                "[Inbound] Fallo al consultar bnetwork para la comprobación de alcanzabilidad: {}",
                e
            );
            false
        }
    };
    if known_incoming {
        return Some(true);
    }

    if let Some(cached) = cached_reachability(peer_hash) {
        return Some(cached);
    }

    // Se intenta sin bloquear: si las 16 comprobaciones simultáneas están
    // ocupadas, se omite esta (el par se registra igualmente con
    // alcanzabilidad NULL y podrá reintentarse más tarde el mismo día).
    let semaphore = REACH_SEM.get_or_init(|| Arc::new(Semaphore::new(MAX_REACHABILITY_CHECKS)));
    let _permit = match semaphore.clone().try_acquire_owned() {
        Ok(p) => p,
        Err(_) => return None,
    };

    let reachable =
        tokio::time::timeout(REACH_TIMEOUT, probe_version_handshake(ip)).await.unwrap_or(false);

    store_reachability(peer_hash, reachable);
    Some(reachable)
}

/// Registra (o acumula) un par entrante en inbound_peers. Nunca se guarda la
/// IP en claro: solo el hash diario del par.
pub async fn record_inbound_peer(
    db: &crate::db::Database,
    ip: IpAddr,
    soft: &str,
    services: &str,
    start_height: i32,
    relay: bool,
    sent_getaddr: bool,
    sent_inv: bool,
    duration_s: i32,
) {
    let net = net_for(ip);
    let peer_hash = peer_hash_for(ip, &today_salt());
    let crawler = is_crawler(soft, sent_getaddr, sent_inv, duration_s);
    let reachable = check_reachability(db, &peer_hash, ip).await;

    let now = Utc::now();
    let day = now.date_naive();

    if let Err(e) = sqlx::query(
        r#"
        INSERT INTO inbound_peers (
            day, peer_hash, net, soft, services, start_height, relay,
            connections, first_seen, last_seen, reachable, crawler,
            sent_getaddr, sent_inv, duration_s
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, 1, $8, $8, $9, $10, $11, $12, $13)
        ON CONFLICT (day, peer_hash, soft, start_height) DO UPDATE SET
            connections = inbound_peers.connections + 1,
            last_seen = EXCLUDED.last_seen,
            crawler = inbound_peers.crawler OR EXCLUDED.crawler,
            sent_getaddr = inbound_peers.sent_getaddr OR EXCLUDED.sent_getaddr,
            sent_inv = inbound_peers.sent_inv OR EXCLUDED.sent_inv,
            duration_s = GREATEST(COALESCE(inbound_peers.duration_s, 0), COALESCE(EXCLUDED.duration_s, 0)),
            reachable = COALESCE(inbound_peers.reachable, EXCLUDED.reachable)
        "#,
    )
    .bind(day)
    .bind(&peer_hash)
    .bind(net)
    .bind(soft)
    .bind(services)
    .bind(start_height)
    .bind(relay)
    .bind(now)
    .bind(reachable)
    .bind(crawler)
    .bind(sent_getaddr)
    .bind(sent_inv)
    .bind(duration_s)
    .execute(&db.0)
    .await
    {
        tracing::warn!(
            target: "p2p",
            "[Inbound] Fallo al registrar el par entrante: {}",
            e
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_hash_is_stable_within_a_day() {
        let salt = [7u8; 32];
        let ip: IpAddr = "203.0.113.5".parse().unwrap();
        assert_eq!(peer_hash_for(ip, &salt), peer_hash_for(ip, &salt));
        // La sal del día no cambia entre llamadas.
        assert_eq!(today_salt(), today_salt());
    }

    #[test]
    fn peer_hash_differs_with_another_salt() {
        let ip: IpAddr = "203.0.113.5".parse().unwrap();
        let a = peer_hash_for(ip, &[1u8; 32]);
        let b = peer_hash_for(ip, &[2u8; 32]);
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }

    #[test]
    fn loopback_is_local() {
        assert_eq!(net_for("127.0.0.1".parse().unwrap()), "local");
        assert_eq!(net_for("::1".parse().unwrap()), "local");
        assert_eq!(
            peer_hash_for("127.0.0.1".parse().unwrap(), &[0u8; 32]),
            "local"
        );
        assert_eq!(net_for("203.0.113.5".parse().unwrap()), "ipv4");
        assert_eq!(net_for("2001:db8::1".parse().unwrap()), "ipv6");
    }

    #[test]
    fn crawler_detection_by_user_agent() {
        assert!(is_crawler("/Bitnodes:2.1.0/", false, false, 60));
        assert!(is_crawler("SATOSHI:0.21.0 (PROBE)", false, false, 60));
        assert!(is_crawler("/Satoshi:0.21.0/ (coinscope.io)", false, false, 60));
        assert!(!is_crawler("/Satoshi:0.21.0/", false, false, 60));
    }

    #[test]
    fn crawler_detection_by_behavior() {
        // getaddr sin inv y conexión corta: comportamiento de crawler.
        assert!(is_crawler("/Satoshi:0.21.0/", true, false, 5));
        // Con inv, o con duración larga, no lo es.
        assert!(!is_crawler("/Satoshi:0.21.0/", true, true, 5));
        assert!(!is_crawler("/Satoshi:0.21.0/", true, false, 10));
        assert!(!is_crawler("/Satoshi:0.21.0/", false, false, 5));
    }
}