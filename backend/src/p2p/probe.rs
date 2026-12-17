//! Comprobación de alcanzabilidad en vivo ("check your node"), al estilo del
//! viejo Bitnodes. Este módulo NO toca la base de datos: se conecta al nodo
//! indicado, intercambia el handshake 'version' y reporta lo recibido.

use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::convert::TryInto;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use bitcoin::consensus::{deserialize, serialize};
use bitcoin::p2p::{message, message_network, ServiceFlags};
use bitcoin::Network;
use serde::Serialize;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;
use tokio_socks::tcp::Socks5Stream;

use crate::common::is_publicly_routable;
use crate::p2p::{build_version_message, i2p_proxy_addr, tor_proxy_addr};

/// Máximo de sondas que pueden ejecutarse a la vez.
pub const MAX_CONCURRENT_PROBES: usize = 8;
/// Máximo de comprobaciones por IP cliente por hora.
pub const CHECKS_PER_HOUR: u32 = 20;
/// Timeout de la sonda completa: 10 s en clearnet, 30 s vía Tor/I2P.
const CLEARNET_TIMEOUT: Duration = Duration::from_secs(10);
const HIDDEN_TIMEOUT: Duration = Duration::from_secs(30);
/// Un payload individual mayor que esto se descarta.
const MAX_MESSAGE_BYTES: usize = 1_000_000;
/// Mensajes que se leen mientras se espera el 'version' del par.
const MAX_MESSAGES_PER_PROBE: usize = 8;
/// IPs cliente que el limitador recuerda antes de podar las expiradas.
const MAX_TRACKED_CLIENTS: usize = 10_000;

/// Nodo a sondar: conexión directa para IPs clearnet, vía el proxy SOCKS de
/// Tor para `.onion` y vía el proxy de I2P para `.b32.i2p`.
#[derive(Debug, Clone)]
pub enum ProbeTarget {
    Clearnet(SocketAddr),
    Tor { address: String, port: u16 },
    I2p { address: String, port: u16 },
}

impl ProbeTarget {
    /// Timeout aplicado a la sonda completa.
    pub fn timeout(&self) -> Duration {
        match self {
            ProbeTarget::Clearnet(_) => CLEARNET_TIMEOUT,
            ProbeTarget::Tor { .. } | ProbeTarget::I2p { .. } => HIDDEN_TIMEOUT,
        }
    }
}

/// Valida la dirección y el puerto aportados por el usuario y construye el
/// objetivo de la sonda. Devuelve `None` si no son válidos (el endpoint
/// responde `400 {"error": "invalid address"}`).
///
/// El puerto debe estar en 1..=65535; las IPs clearnet deben pasar
/// `is_publicly_routable` (protección SSRF) y los hostnames onion/i2p deben
/// coincidir con sus formatos.
pub fn parse_probe_target(address: &str, port: u16) -> Option<ProbeTarget> {
    if port == 0 {
        return None;
    }

    let address = address.trim();
    if address.is_empty() {
        return None;
    }

    if let Ok(ip) = address.parse::<IpAddr>() {
        return is_publicly_routable(ip)
            .then(|| ProbeTarget::Clearnet(SocketAddr::new(ip, port)));
    }

    let lowered = address.to_ascii_lowercase();
    if let Some(onion) = lowered.strip_suffix(".onion") {
        return is_valid_onion_label(onion)
            .then(|| ProbeTarget::Tor { address: onion.to_string(), port });
    }
    if let Some(i2p) = lowered.strip_suffix(".b32.i2p") {
        return is_valid_i2p_label(i2p)
            .then(|| ProbeTarget::I2p { address: i2p.to_string(), port });
    }

    None
}

/// Etiqueta base32 (alfabeto minúsculo `a-z2-7` de RFC 4648), como la que
/// usan las direcciones onion e i2p.
fn is_base32_label(label: &str) -> bool {
    !label.is_empty()
        && label
            .chars()
            .all(|c| c.is_ascii_lowercase() || ('2'..='7').contains(&c))
}

/// Onion v2 (16 caracteres) y onion v3 (56 caracteres).
fn is_valid_onion_label(label: &str) -> bool {
    (label.len() == 16 || label.len() == 56) && is_base32_label(label)
}

/// Destino base32 de I2P (52 caracteres).
fn is_valid_i2p_label(label: &str) -> bool {
    label.len() == 52 && is_base32_label(label)
}

/// Resultado de una sonda en vivo. `latency_ms` es el tiempo en milisegundos
/// desde el inicio de la sonda hasta recibir el 'version' del par; `error`
/// contiene un motivo corto cuando el nodo no es alcanzable.
#[derive(Debug, Serialize)]
pub struct ProbeResult {
    pub reachable: bool,
    pub latency_ms: Option<u64>,
    pub user_agent: Option<String>,
    pub protocol_version: Option<i32>,
    pub services: Vec<String>,
    pub start_height: Option<i32>,
    pub error: Option<String>,
}

/// Realiza la sonda en vivo: se conecta al objetivo, envía un mensaje
/// 'version' construido igual que en `converse()`, espera a que llegue el
/// 'version' del par y cierra la conexión. No toca la base de datos.
pub async fn probe(target: ProbeTarget, probe_timeout: Duration) -> ProbeResult {
    let started = Instant::now();

    match timeout(probe_timeout, run_probe(&target)).await {
        Ok(Ok(version)) => ProbeResult {
            reachable: true,
            latency_ms: Some(started.elapsed().as_millis() as u64),
            user_agent: Some(version.user_agent),
            protocol_version: Some(version.version as i32),
            services: service_flag_names(version.services),
            start_height: Some(version.start_height),
            error: None,
        },
        Ok(Err(reason)) => unreachable_result(reason),
        Err(_) => unreachable_result("connection timed out".to_string()),
    }
}

fn unreachable_result(error: String) -> ProbeResult {
    ProbeResult {
        reachable: false,
        latency_ms: None,
        user_agent: None,
        protocol_version: None,
        services: Vec::new(),
        start_height: None,
        error: Some(error),
    }
}

async fn run_probe(target: &ProbeTarget) -> Result<message_network::VersionMessage, String> {
    match target {
        ProbeTarget::Clearnet(address) => {
            let mut stream = TcpStream::connect(*address)
                .await
                .map_err(|e| connection_error(&e))?;
            let version = build_version_message(*address).map_err(|e| e.to_string())?;
            exchange_version(&mut stream, version).await
        }
        ProbeTarget::Tor { address, port } => {
            let mut stream = Socks5Stream::connect(tor_proxy_addr(), (address.as_str(), *port))
                .await
                .map_err(|_| "tor proxy connection failed".to_string())?;
            let dummy_address: SocketAddr = "0.0.0.0:0".parse().expect("dirección dummy válida");
            let version = build_version_message(dummy_address).map_err(|e| e.to_string())?;
            exchange_version(&mut stream, version).await
        }
        ProbeTarget::I2p { address, port } => {
            let mut stream = Socks5Stream::connect(i2p_proxy_addr(), (address.as_str(), *port))
                .await
                .map_err(|_| "i2p proxy connection failed".to_string())?;
            let dummy_address: SocketAddr = "0.0.0.0:0".parse().expect("dirección dummy válida");
            let version = build_version_message(dummy_address).map_err(|e| e.to_string())?;
            exchange_version(&mut stream, version).await
        }
    }
}

/// Envía el mensaje 'version' y lee mensajes hasta que llega el 'version'
/// del par (respondiendo pings con pongs de camino).
async fn exchange_version<S>(
    stream: &mut S,
    version: message::NetworkMessage,
) -> Result<message_network::VersionMessage, String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let first_message = message::RawNetworkMessage::new(Network::Bitcoin.magic(), version);
    stream
        .write_all(serialize(&first_message).as_slice())
        .await
        .map_err(|_| "failed to send 'version'".to_string())?;

    for _ in 0..MAX_MESSAGES_PER_PROBE {
        let mut header = [0u8; 24];
        stream.read_exact(&mut header).await.map_err(read_error)?;

        let payload_size =
            u32::from_le_bytes(header[16..20].try_into().expect("4 bytes")) as usize;
        if payload_size > MAX_MESSAGE_BYTES {
            return Err("message payload too large".to_string());
        }

        let mut payload = vec![0u8; payload_size];
        stream.read_exact(&mut payload).await.map_err(read_error)?;

        let full_message = [&header[..], &payload[..]].concat();
        let reply: message::RawNetworkMessage = deserialize(&full_message)
            .map_err(|_| "invalid message from peer".to_string())?;

        match reply.payload() {
            message::NetworkMessage::Version(version_msg) => {
                return Ok(version_msg.clone());
            }
            message::NetworkMessage::Ping(nonce) => {
                let pong = message::RawNetworkMessage::new(
                    Network::Bitcoin.magic(),
                    message::NetworkMessage::Pong(*nonce),
                );
                let _ = stream.write_all(serialize(&pong).as_slice()).await;
            }
            _ => {}
        }
    }

    Err("peer did not send a 'version' message".to_string())
}

fn read_error(error: std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::UnexpectedEof => "connection closed by peer".to_string(),
        _ => connection_error(&error),
    }
}

fn connection_error(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::ConnectionRefused => "connection refused".to_string(),
        std::io::ErrorKind::ConnectionReset => "connection reset by peer".to_string(),
        std::io::ErrorKind::TimedOut => "connection timed out".to_string(),
        std::io::ErrorKind::HostUnreachable => "host unreachable".to_string(),
        _ => "connection error".to_string(),
    }
}

/// Nombres de los service flags conocidos anunciados en el 'version' del par.
fn service_flag_names(flags: ServiceFlags) -> Vec<String> {
    const KNOWN_FLAGS: &[(ServiceFlags, &str)] = &[
        (ServiceFlags::NETWORK, "network"),
        (ServiceFlags::NETWORK_LIMITED, "network_limited"),
        (ServiceFlags::BLOOM, "bloom"),
        (ServiceFlags::WITNESS, "witness"),
        (ServiceFlags::COMPACT_FILTERS, "compact_filters"),
        (ServiceFlags::P2P_V2, "p2p_v2"),
    ];

    KNOWN_FLAGS
        .iter()
        .filter(|(flag, _)| flags.has(*flag))
        .map(|(_, name)| (*name).to_string())
        .collect()
}

static PROBE_SEMAPHORE: OnceLock<Arc<Semaphore>> = OnceLock::new();

/// Intenta adquirir uno de los `MAX_CONCURRENT_PROBES` permits de sondas
/// simultáneas. Devuelve `None` si todos están ocupados (el endpoint
/// responde `429 {"error": "busy, retry"}`).
pub fn try_acquire_probe_slot() -> Option<OwnedSemaphorePermit> {
    PROBE_SEMAPHORE
        .get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_PROBES)))
        .clone()
        .try_acquire_owned()
        .ok()
}

/// Limitador de abuso por IP cliente en memoria: como máximo `limit`
/// comprobaciones por `window`. El tiempo actual se inyecta (`now`) para
/// que la lógica pueda probarse en unidades sin esperas.
pub struct RateLimiter {
    limit: u32,
    window: Duration,
    entries: Mutex<HashMap<IpAddr, (SystemTime, u32)>>,
}

impl RateLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// Registra una comprobación de `ip` en el instante `now`. Devuelve
    /// `true` si está permitida y `false` si superó el límite de la ventana
    /// actual.
    pub fn allow(&self, ip: IpAddr, now: SystemTime) -> bool {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if entries.len() >= MAX_TRACKED_CLIENTS {
            entries.retain(|_, (start, _)| {
                now.duration_since(*start)
                    .map_or(true, |age| age < self.window)
            });
            // Si sigue llena, no se admiten clientes nuevos: la tabla no
            // puede crecer sin límite con IPs distintas.
            if entries.len() >= MAX_TRACKED_CLIENTS && !entries.contains_key(&ip) {
                return false;
            }
        }

        match entries.entry(ip) {
            Entry::Vacant(vacant) => {
                vacant.insert((now, 1));
                true
            }
            Entry::Occupied(mut occupied) => {
                let (start, count) = occupied.get_mut();
                let elapsed = now.duration_since(*start).unwrap_or_default();
                if elapsed >= self.window {
                    *start = now;
                    *count = 1;
                    true
                } else if *count < self.limit {
                    *count += 1;
                    true
                } else {
                    false
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn ip(last_octet: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, last_octet))
    }

    fn base_time() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000)
    }

    #[test]
    fn public_ipv4_is_accepted() {
        assert!(matches!(
            parse_probe_target("8.8.8.8", 8333),
            Some(ProbeTarget::Clearnet(addr))
                if addr.ip() == IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)) && addr.port() == 8333
        ));
    }

    #[test]
    fn public_ipv6_is_accepted() {
        assert!(matches!(
            parse_probe_target("2001:4860:4860::8888", 8333),
            Some(ProbeTarget::Clearnet(_))
        ));
    }

    #[test]
    fn non_public_ips_are_rejected() {
        for address in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.1.1",
            "100.64.0.1",
            "224.0.0.1",
            "0.0.0.0",
            "::1",
            "fc00::1",
            "fe80::1",
        ] {
            assert!(
                parse_probe_target(address, 8333).is_none(),
                "{} debería rechazarse",
                address
            );
        }
    }

    #[test]
    fn port_zero_is_rejected() {
        assert!(parse_probe_target("8.8.8.8", 0).is_none());
    }

    #[test]
    fn valid_onion_addresses_are_accepted() {
        let v2 = "a".repeat(16);
        let v3 = "a".repeat(56);
        assert!(matches!(
            parse_probe_target(&format!("{}.onion", v2), 8333),
            Some(ProbeTarget::Tor { port, .. }) if port == 8333
        ));
        assert!(matches!(
            parse_probe_target(&format!("{}.onion", v3), 8333),
            Some(ProbeTarget::Tor { .. })
        ));
    }

    #[test]
    fn malformed_onion_addresses_are_rejected() {
        for address in [
            "a.onion".to_string(),                // demasiado corta
            "a".repeat(15) + ".onion",            // v2 incorrecta
            "a".repeat(57) + ".onion",            // v3 incorrecta
            "0123456789abcdef.onion".to_string(), // dígitos fuera del alfabeto base32
            "a_b.onion".to_string(),
        ] {
            assert!(
                parse_probe_target(&address, 8333).is_none(),
                "{} debería rechazarse",
                address
            );
        }
    }

    #[test]
    fn valid_i2p_address_is_accepted() {
        assert!(matches!(
            parse_probe_target(&("a".repeat(52) + ".b32.i2p"), 8333),
            Some(ProbeTarget::I2p { port, .. }) if port == 8333
        ));
    }

    #[test]
    fn malformed_i2p_addresses_are_rejected() {
        for address in [
            "short.b32.i2p".to_string(),
            "a".repeat(51) + ".b32.i2p",
            "a!.b32.i2p".to_string(),
        ] {
            assert!(
                parse_probe_target(&address, 8333).is_none(),
                "{} debería rechazarse",
                address
            );
        }
    }

    #[test]
    fn garbage_addresses_are_rejected() {
        for address in ["", "   ", "example.com", "not an address", "8.8.8.8:8333"] {
            assert!(
                parse_probe_target(address, 8333).is_none(),
                "{:?} debería rechazarse",
                address
            );
        }
    }

    #[test]
    fn probe_timeout_depends_on_target() {
        assert_eq!(
            ProbeTarget::Clearnet("8.8.8.8:8333".parse().unwrap()).timeout(),
            Duration::from_secs(10)
        );
        assert_eq!(
            ProbeTarget::Tor { address: "a".repeat(56), port: 8333 }.timeout(),
            Duration::from_secs(30)
        );
        assert_eq!(
            ProbeTarget::I2p { address: "a".repeat(52), port: 8333 }.timeout(),
            Duration::from_secs(30)
        );
    }

    #[test]
    fn rate_limiter_allows_up_to_the_limit() {
        let limiter = RateLimiter::new(3, Duration::from_secs(3600));
        let now = base_time();
        let client = ip(1);

        assert!(limiter.allow(client, now));
        assert!(limiter.allow(client, now));
        assert!(limiter.allow(client, now));
        assert!(!limiter.allow(client, now));
        assert!(!limiter.allow(client, now));
    }

    #[test]
    fn rate_limiter_resets_after_the_window() {
        let limiter = RateLimiter::new(2, Duration::from_secs(3600));
        let base = base_time();
        let client = ip(1);

        assert!(limiter.allow(client, base));
        assert!(limiter.allow(client, base + Duration::from_secs(60)));
        assert!(!limiter.allow(client, base + Duration::from_secs(120)));

        // Ventana nueva: el contador se reinicia.
        let next_window = base + Duration::from_secs(3600);
        assert!(limiter.allow(client, next_window));
        assert!(limiter.allow(client, next_window + Duration::from_secs(1)));
        assert!(!limiter.allow(client, next_window + Duration::from_secs(2)));
    }

    #[test]
    fn rate_limiter_tracks_each_ip_independently() {
        let limiter = RateLimiter::new(1, Duration::from_secs(3600));
        let now = base_time();

        assert!(limiter.allow(ip(1), now));
        assert!(!limiter.allow(ip(1), now));
        assert!(limiter.allow(ip(2), now));
    }

    #[test]
    fn rate_limiter_prunes_stale_entries() {
        let limiter = RateLimiter::new(1, Duration::from_secs(3600));
        let base = base_time();
        let client = ip(1);

        assert!(limiter.allow(client, base));
        assert!(!limiter.allow(client, base)); // límite alcanzado

        // Se llena la tabla con otros clientes después de la ventana: la
        // entrada de `client` se poda y este puede comprobarse de nuevo.
        let later = base + Duration::from_secs(7200);
        for i in 0..MAX_TRACKED_CLIENTS - 1 {
            let octets = [
                ((i >> 24) & 0xFF) as u8,
                ((i >> 16) & 0xFF) as u8,
                ((i >> 8) & 0xFF) as u8,
                (i & 0xFF) as u8,
            ];
            assert!(limiter.allow(IpAddr::V4(Ipv4Addr::from(octets)), later));
        }

        assert!(limiter.allow(client, later));
    }

    #[test]
    fn rate_limiter_no_crece_por_encima_del_tope() {
        let limiter = RateLimiter::new(20, Duration::from_secs(3600));
        let base = base_time();
        for i in 0..MAX_TRACKED_CLIENTS {
            let octets = [10, ((i >> 16) & 0xFF) as u8, ((i >> 8) & 0xFF) as u8, (i & 0xFF) as u8];
            assert!(limiter.allow(IpAddr::V4(Ipv4Addr::from(octets)), base));
        }
        // Tabla llena con entradas vigentes: un cliente nuevo se rechaza...
        assert!(!limiter.allow(ip(250), base));
        // ...pero uno ya registrado sigue contando con normalidad.
        assert!(limiter.allow(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), base));
        assert!(limiter.entries.lock().unwrap().len() <= MAX_TRACKED_CLIENTS);
    }
}