//! Registro de pares entrantes: sirve para estimar cuántos nodos no
//! escuchan y para decir a quien consulte su dirección cuándo se conectó por
//! última vez. La IP se guarda en claro para uso interno; la API solo publica
//! agregados y la consulta de una dirección concreta.

use std::collections::{HashMap, VecDeque};
use std::convert::TryInto;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use bitcoin::consensus::{deserialize, serialize};
use bitcoin::p2p::message;
use bitcoin::Network;
use chrono::{DateTime, NaiveDate, Utc};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Semaphore;

struct InboundState {
    date: NaiveDate,
    /// Resultado de la comprobación de alcanzabilidad por IP: a lo sumo se
    /// comprueba una vez por IP y día.
    reach_cache: HashMap<IpAddr, bool>,
}

static STATE: OnceLock<Mutex<InboundState>> = OnceLock::new();

fn state() -> &'static Mutex<InboundState> {
    STATE.get_or_init(|| {
        Mutex::new(InboundState {
            date: Utc::now().date_naive(),
            reach_cache: HashMap::new(),
        })
    })
}

/// Caché del día en curso: se vacía al cambiar la fecha UTC.
fn with_cache<R>(f: impl FnOnce(&mut HashMap<IpAddr, bool>) -> R) -> R {
    let mut st = state().lock().unwrap();
    let today = Utc::now().date_naive();
    if st.date != today {
        st.date = today;
        st.reach_cache.clear();
    }
    f(&mut st.reach_cache)
}

fn cached_reachability(ip: IpAddr) -> Option<bool> {
    with_cache(|c| c.get(&ip).copied())
}

fn store_reachability(ip: IpAddr, reachable: bool) {
    with_cache(|c| {
        c.insert(ip, reachable);
    })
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

/// Punto de referencia (vantage) desde el que este servidor ve las
/// conexiones entrantes. Se lee una sola vez de CRAWLY_VANTAGE.
static VANTAGE: OnceLock<String> = OnceLock::new();

/// Normaliza el valor del vantage: se recortan los espacios y, si falta o
/// queda vacío, se usa 'main'.
fn parse_vantage(raw: Option<&str>) -> String {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) => v.to_string(),
        None => "main".to_string(),
    }
}

/// Vantage de este servidor ('main' por defecto); se lee una única vez.
pub fn vantage() -> &'static str {
    VANTAGE.get_or_init(|| {
        parse_vantage(std::env::var("CRAWLY_VANTAGE").ok().as_deref())
    })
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
/// por IP y día.
async fn check_reachability(db: &crate::db::Database, ip: IpAddr) -> Option<bool> {
    if ip.is_loopback() || !crate::common::is_publicly_routable(ip) {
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

    if let Some(cached) = cached_reachability(ip) {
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

    store_reachability(ip, reachable);
    Some(reachable)
}

/// Registro de par entrante pendiente de escribir en inbound_peers: los
/// mismos datos que escribiría record_inbound_peer.
#[derive(Clone)]
struct PendingRecord {
    day: NaiveDate,
    ip: IpAddr,
    net: &'static str,
    soft: String,
    services: String,
    start_height: i32,
    relay: bool,
    crawler: bool,
    sent_getaddr: bool,
    sent_inv: bool,
    duration_s: i32,
    reachable: Option<bool>,
    /// Momento en que se observó el par (first_seen/last_seen).
    seen_at: DateTime<Utc>,
}

/// Máximo de registros pendientes en la cola de reintento.
const MAX_PENDING_RECORDS: usize = 10_000;

/// Cola de registros entrantes pendientes de escribir: si la BBDD falla al
/// registrar un par, el registro se encola y lo reintenta flush_queue.
static PENDING: OnceLock<Mutex<VecDeque<PendingRecord>>> = OnceLock::new();

fn pending_queue() -> &'static Mutex<VecDeque<PendingRecord>> {
    PENDING.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Momento del último aviso de cola llena (como mucho uno por hora).
static LAST_DROP_WARN: OnceLock<Mutex<Option<DateTime<Utc>>>> = OnceLock::new();

fn last_drop_warn() -> &'static Mutex<Option<DateTime<Utc>>> {
    LAST_DROP_WARN.get_or_init(|| Mutex::new(None))
}

/// Añade 'item' al final de la cola. Si supera 'cap', descarta el más
/// antiguo y devuelve true; devuelve false si el item entra sin descarte.
fn push_bounded<T>(q: &mut VecDeque<T>, item: T, cap: usize) -> bool {
    q.push_back(item);
    if q.len() > cap {
        q.pop_front();
        true
    } else {
        false
    }
}

/// Encola un registro pendiente; si la cola estaba llena (y se descartó el
/// más antiguo), avisa como mucho una vez por hora.
fn enqueue_record(rec: PendingRecord) {
    let dropped = {
        let mut q = pending_queue().lock().unwrap();
        push_bounded(&mut q, rec, MAX_PENDING_RECORDS)
    };
    if dropped {
        let now = Utc::now();
        let mut last = last_drop_warn().lock().unwrap();
        let due = match *last {
            Some(t) => now.signed_duration_since(t).num_minutes() >= 60,
            None => true,
        };
        if due {
            *last = Some(now);
            tracing::warn!(
                target: "p2p",
                "[Inbound] Cola de reintentos llena ({} registros); se descarta el más antiguo.",
                MAX_PENDING_RECORDS
            );
        }
    }
}

/// Inserta (o acumula) un registro en inbound_peers.
async fn upsert_inbound_peer(
    db: &crate::db::Database,
    rec: &PendingRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO inbound_peers (
            day, vantage, ip, net, soft, services, start_height, relay,
            connections, first_seen, last_seen, reachable, crawler,
            sent_getaddr, sent_inv, duration_s
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 1, $9, $9, $10, $11, $12, $13, $14)
        ON CONFLICT (day, vantage, ip, soft, start_height) DO UPDATE SET
            connections = inbound_peers.connections + 1,
            last_seen = EXCLUDED.last_seen,
            crawler = inbound_peers.crawler OR EXCLUDED.crawler,
            sent_getaddr = inbound_peers.sent_getaddr OR EXCLUDED.sent_getaddr,
            sent_inv = inbound_peers.sent_inv OR EXCLUDED.sent_inv,
            duration_s = GREATEST(COALESCE(inbound_peers.duration_s, 0), COALESCE(EXCLUDED.duration_s, 0)),
            reachable = COALESCE(inbound_peers.reachable, EXCLUDED.reachable)
        "#,
    )
    .bind(rec.day)
    .bind(vantage())
    .bind(rec.ip.to_string())
    .bind(rec.net)
    .bind(&rec.soft)
    .bind(&rec.services)
    .bind(rec.start_height)
    .bind(rec.relay)
    .bind(rec.seen_at)
    .bind(rec.reachable)
    .bind(rec.crawler)
    .bind(rec.sent_getaddr)
    .bind(rec.sent_inv)
    .bind(rec.duration_s)
    .execute(&db.0)
    .await
    .map(|_| ())
}

/// Registra (o acumula) un par entrante en inbound_peers. Si la BBDD falla,
/// el registro se encola para que flush_queue lo reintente más tarde.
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
    let now = Utc::now();
    let rec = PendingRecord {
        day: now.date_naive(),
        ip,
        net: net_for(ip),
        soft: soft.to_string(),
        services: services.to_string(),
        start_height,
        relay,
        crawler: is_crawler(soft, sent_getaddr, sent_inv, duration_s),
        sent_getaddr,
        sent_inv,
        duration_s,
        reachable: check_reachability(db, ip).await,
        seen_at: now,
    };

    if let Err(e) = upsert_inbound_peer(db, &rec).await {
        tracing::warn!(
            target: "p2p",
            "[Inbound] Fallo al registrar el par entrante; se encola para reintentarlo: {}",
            e
        );
        enqueue_record(rec);
    }
}

/// Reintenta los registros pendientes de la cola en orden. Se detiene en el
/// primer fallo: ese registro (y el resto) siguen en la cola para el próximo
/// intento.
pub async fn flush_queue(db: &crate::db::Database) {
    loop {
        let rec = pending_queue().lock().unwrap().pop_front();
        let Some(rec) = rec else { return };

        if let Err(e) = upsert_inbound_peer(db, &rec).await {
            tracing::warn!(
                target: "p2p",
                "[Inbound] Fallo al reintentar un registro pendiente; se detiene el vaciado: {}",
                e
            );
            pending_queue().lock().unwrap().push_front(rec);
            return;
        }

        tracing::debug!(
            target: "p2p",
            "[Inbound] Registro pendiente reintentado con éxito."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_is_local() {
        assert_eq!(net_for("127.0.0.1".parse().unwrap()), "local");
        assert_eq!(net_for("::1".parse().unwrap()), "local");
        assert_eq!(net_for("203.0.113.5".parse().unwrap()), "ipv4");
        assert_eq!(net_for("2001:db8::1".parse().unwrap()), "ipv6");
    }

    #[test]
    fn parse_vantage_defaults_and_trims() {
        assert_eq!(parse_vantage(None), "main");
        assert_eq!(parse_vantage(Some("")), "main");
        assert_eq!(parse_vantage(Some("   ")), "main");
        assert_eq!(parse_vantage(Some(" eu-1 ")), "eu-1");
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

    #[test]
    fn push_bounded_within_capacity() {
        let mut q: VecDeque<u32> = VecDeque::new();
        assert!(!push_bounded(&mut q, 1, 3));
        assert!(!push_bounded(&mut q, 2, 3));
        assert!(!push_bounded(&mut q, 3, 3));
        assert_eq!(q.len(), 3);
        assert_eq!(q.into_iter().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn push_bounded_drops_oldest_over_capacity() {
        let mut q: VecDeque<u32> = VecDeque::new();
        assert!(!push_bounded(&mut q, 1, 2));
        assert!(!push_bounded(&mut q, 2, 2));
        // Al superar la capacidad se descarta el más antiguo (1).
        assert!(push_bounded(&mut q, 3, 2));
        assert_eq!(q.len(), 2);
        assert_eq!(q.into_iter().collect::<Vec<_>>(), vec![2, 3]);
    }

    #[test]
    fn push_bounded_zero_capacity_keeps_nothing() {
        let mut q: VecDeque<u32> = VecDeque::new();
        assert!(push_bounded(&mut q, 1, 0));
        assert!(q.is_empty());
    }

    #[test]
    fn push_bounded_preserves_order() {
        let mut q: VecDeque<&str> = VecDeque::new();
        for i in 0..5 {
            push_bounded(&mut q, match i {
                0 => "a",
                1 => "b",
                2 => "c",
                3 => "d",
                _ => "e",
            }, 10);
        }
        let order: Vec<&str> = q.into_iter().collect();
        assert_eq!(order, vec!["a", "b", "c", "d", "e"]);
    }
}