extern crate bitcoin;
extern crate data_encoding;
extern crate rand;

use crate::common::{is_publicly_routable, type_address};
use anyhow::{Context, Result};
use rand::Rng;

use std::convert::TryInto;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use self::bitcoin::consensus::{deserialize, serialize};
use self::bitcoin::p2p::{address, message, message_network, ServiceFlags};
use bitcoin::Network;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_socks::tcp::Socks5Stream;

use sha3::{Digest, Sha3_256};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

static TOR_PROXY_ADDR: OnceLock<String> = OnceLock::new();

/// Direcciones públicas propias que se anuncian a la red (variable
/// CRAWLY_ANNOUNCE, "ip:puerto" separadas por comas). Sin ella no se anuncia.
static ANNOUNCE_ADDRS: OnceLock<Vec<SocketAddr>> = OnceLock::new();
/// Ventana de una hora y anuncios enviados en ella.
static ANNOUNCE_WINDOW: std::sync::Mutex<(Option<Instant>, u32)> = std::sync::Mutex::new((None, 0));
/// Contador de handshakes, para anunciar solo en 1 de cada ANNOUNCE_EVERY.
static HANDSHAKES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const ANNOUNCE_EVERY: u64 = 10;
const ANNOUNCE_MAX_PER_HOUR: u32 = 120;

fn announce_addrs() -> &'static [SocketAddr] {
    ANNOUNCE_ADDRS.get_or_init(|| {
        std::env::var("CRAWLY_ANNOUNCE")
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| s.trim().parse::<SocketAddr>().ok())
            .filter(|a| is_publicly_routable(a.ip()))
            .collect()
    })
}

/// ¿Toca anunciarse en este handshake? Moderado: 1 de cada ANNOUNCE_EVERY
/// handshakes y como mucho ANNOUNCE_MAX_PER_HOUR por hora (un nodo de
/// Bitcoin Core se anuncia a cada par saliente una vez al día).
fn should_announce() -> bool {
    if announce_addrs().is_empty() {
        return false;
    }
    if HANDSHAKES.fetch_add(1, Ordering::Relaxed) % ANNOUNCE_EVERY != 0 {
        return false;
    }
    let mut w = ANNOUNCE_WINDOW.lock().unwrap();
    let now = Instant::now();
    match w.0 {
        Some(start) if now.duration_since(start) < Duration::from_secs(3600) => {}
        _ => *w = (Some(now), 0),
    }
    if w.1 >= ANNOUNCE_MAX_PER_HOUR {
        return false;
    }
    w.1 += 1;
    true
}

/// Como should_announce (misma ventana de una hora y límite de
/// ANNOUNCE_MAX_PER_HOUR), pero sin el muestreo de 1 de cada
/// ANNOUNCE_EVERY: lo usa el anunciante del modo escucha, que se anuncia a
/// nodos aleatorios y no puede depender de los handshakes del crawler.
pub fn announce_allowed_unsampled() -> bool {
    if announce_addrs().is_empty() {
        return false;
    }
    let mut w = ANNOUNCE_WINDOW.lock().unwrap();
    let now = Instant::now();
    match w.0 {
        Some(start) if now.duration_since(start) < Duration::from_secs(3600) => {}
        _ => *w = (Some(now), 0),
    }
    if w.1 >= ANNOUNCE_MAX_PER_HOUR {
        return false;
    }
    w.1 += 1;
    true
}

/// Mensaje 'addr' con nuestras direcciones públicas y la hora actual, como
/// el autoanuncio de un nodo que escucha.
fn self_announcement() -> message::RawNetworkMessage {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);
    let services = ServiceFlags::NETWORK | ServiceFlags::WITNESS;
    let entries = announce_addrs()
        .iter()
        .map(|a| (now, address::Address::new(a, services)))
        .collect();
    message::RawNetworkMessage::new(Network::Bitcoin.magic(), message::NetworkMessage::Addr(entries))
}

/// Anuncio saliente del modo escucha: completa el handshake con un nodo
/// (conexión TCP con 10 s de margen y espera de 'verack' con 10 s) y, si la
/// moderación horaria lo permite, le envía el autoanuncio 'addr'. Los fallos
/// se devuelven al llamante, que los registra en nivel debug.
pub async fn announce_to(addr: SocketAddr) -> Result<()> {
    if !announce_allowed_unsampled() {
        return Ok(());
    }

    let mut stream = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(addr))
        .await
        .context(format!(
            "Timeout al conectar con {} para el anuncio",
            addr
        ))?
        .context(format!("Fallo al conectar con {} para el anuncio", addr))?;

    let version_message = build_version_message(addr)?;
    let first_message = message::RawNetworkMessage::new(Network::Bitcoin.magic(), version_message);
    stream
        .write_all(serialize(&first_message).as_slice())
        .await
        .context(format!(
            "Fallo al enviar 'version' a {} para el anuncio",
            addr
        ))?;

    // Se esperan los mensajes hasta recibir 'verack' (10 s en total); el
    // resto de mensajes se ignoran.
    let got_verack = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match read_peer_message(&mut stream).await {
                Ok(Some(msg)) => match msg.payload() {
                    // Hay que contestar a su 'version' con nuestro 'verack':
                    // sin él el handshake no termina y el nodo descarta el 'addr'.
                    message::NetworkMessage::Version(_) => {
                        let verack = message::RawNetworkMessage::new(
                            Network::Bitcoin.magic(),
                            message::NetworkMessage::Verack,
                        );
                        if stream.write_all(serialize(&verack).as_slice()).await.is_err() {
                            return false;
                        }
                    }
                    message::NetworkMessage::Verack => return true,
                    _ => {}
                },
                Ok(None) => return false,
                Err(_) => return false,
            }
        }
    })
    .await
    .unwrap_or(false);

    if !got_verack {
        anyhow::bail!("No se recibió 'verack' de {}", addr);
    }

    stream
        .write_all(serialize(&self_announcement()).as_slice())
        .await
        .context(format!("Fallo al enviar el autoanuncio a {}", addr))?;

    tracing::debug!(target: "p2p", "Autoanuncio enviado a {} (modo escucha)", addr);

    // Se cierra la conexión: el par ya ha recibido nuestro anuncio.
    stream.shutdown().await.ok();
    Ok(())
}
static I2P_PROXY_ADDR: OnceLock<String> = OnceLock::new();

pub(crate) fn tor_proxy_addr() -> &'static str {
    TOR_PROXY_ADDR.get_or_init(|| {
        std::env::var("TOR_PROXY").unwrap_or_else(|_| "127.0.0.1:9050".to_string())
    })
}

pub(crate) fn i2p_proxy_addr() -> &'static str {
    I2P_PROXY_ADDR.get_or_init(|| {
        std::env::var("I2P_PROXY").unwrap_or_else(|_| "127.0.0.1:4446".to_string())
    })
}

async fn handle_stream<S>(
    db: &crate::db::Database,
    address_str: String,
    mut stream: S,
    handshake_completed: Arc<AtomicBool>,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    // Un par suele anunciar primero un addr pequeño y no solicitado antes de
    // la respuesta real a getaddr (hasta 1000 entradas), así que seguimos
    // leyendo mensajes addr/addrv2 hasta que la fase de descubrimiento termine.
    const ADDR_REPLY_MIN_ENTRIES: usize = 10;
    const MAX_ADDR_MESSAGES: usize = 5;
    const ADDR_WAIT: Duration = Duration::from_secs(15);

    let mut addr_messages_processed: usize = 0;
    let mut getaddr_sent_at: Option<tokio::time::Instant> = None;

    loop {
        let mut header_buf = [0u8; 24];

        let header_read = match getaddr_sent_at {
            Some(sent_at) => {
                let elapsed = sent_at.elapsed();
                if elapsed >= ADDR_WAIT {
                    tracing::debug!(target: "p2p", "Fin normal: han pasado {}s desde 'getaddr' con {} sin respuesta de direcciones.", ADDR_WAIT.as_secs(), address_str);
                    return Ok(());
                }
                tokio::time::timeout(ADDR_WAIT - elapsed, stream.read_exact(&mut header_buf)).await
            }
            None => Ok(stream.read_exact(&mut header_buf).await),
        };

        match header_read {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => {
                tracing::warn!(target: "p2p", "Fallo al leer el header desde {}: {}. Conexión cerrada.", address_str, e);
                return Err(anyhow::Error::from(e)
                    .context(format!("Fallo al leer header desde {}", address_str)));
            }
            Err(_) => {
                tracing::debug!(target: "p2p", "Timeout leyendo el header desde {} tras 'getaddr'; fin normal.", address_str);
                return Ok(());
            }
        }

        let payload_size_bytes: [u8; 4] = header_buf[16..20]
            .try_into()
            .context("No se pudieron leer los bytes del tamaño del payload")?;
        let payload_size = u32::from_le_bytes(payload_size_bytes) as usize;

        if payload_size > 1_000_000 {
            tracing::warn!(target: "p2p", "Payload demasiado grande ({}) recibido desde {}. Descartando.", payload_size, address_str);
            return Err(anyhow::anyhow!(
                "Payload demasiado grande ({}) desde {}",
                payload_size,
                address_str
            ));
        }

        let mut payload_buf = vec![0u8; payload_size];
        if let Err(e) = stream.read_exact(&mut payload_buf).await {
            tracing::warn!(target: "p2p", "Fallo al leer el payload desde {}: {}. Conexión cerrada.", address_str, e);
            return Err(anyhow::Error::from(e)
                .context(format!("Fallo al leer payload desde {}", address_str)));
        }

        let mut full_message_buf = Vec::with_capacity(24 + payload_size);
        full_message_buf.extend_from_slice(&header_buf);
        full_message_buf.extend_from_slice(&payload_buf);

        let reply: message::RawNetworkMessage = match deserialize(&full_message_buf) {
            Ok(msg) => msg,
            Err(e) => {
                tracing::warn!(target: "p2p", "Mensaje inválido recibido de {}: {}. Ignorando.", address_str, e);
                return Err(anyhow::Error::from(e)
                    .context(format!("Mensaje inválido desde {}", address_str)));
            }
        };

        tracing::debug!(target: "p2p", "Recibido mensaje '{}' de {}", reply.payload().cmd(), address_str);

        match reply.payload() {
            message::NetworkMessage::Version(x) => {
                // Bitcoin Core limita el user agent a 256 caracteres; se recorta igual
                // para que un nodo no pueda guardar cadenas enormes en la BD.
                let soft_recortado: String = x.user_agent.chars().take(256).collect();
                let soft = &soft_recortado;
                let services = &x.services.to_string();
                let protocol_version = x.version as i32;
                let start_height = x.start_height;
                let relay = x.relay;

                if let Err(e) = db.handle_successful_connection(&address_str).await {
                    tracing::error!("Fallo de BBDD (handle_success) para {}: {}", address_str, e);
                }

                handshake_completed.store(true, Ordering::Release);

                if let Err(e) = db
                    .update_handshake_info(
                        &address_str,
                        soft,
                        services,
                        protocol_version,
                        start_height,
                        relay,
                    )
                    .await
                {
                    tracing::error!("Fallo de BBDD (handshake_info) para {}: {}", address_str, e);
                }

                let sendaddrv2_message = message::RawNetworkMessage::new(
                    Network::Bitcoin.magic(),
                    message::NetworkMessage::SendAddrV2,
                );
                stream
                    .write_all(serialize(&sendaddrv2_message).as_slice())
                    .await
                    .context("Fallo al enviar 'sendaddrv2'")?;

                let second_message = message::RawNetworkMessage::new(
                    Network::Bitcoin.magic(),
                    message::NetworkMessage::Verack,
                );
                stream
                    .write_all(serialize(&second_message).as_slice())
                    .await
                    .context("Fallo al enviar 'verack'")?;
            }
            message::NetworkMessage::Verack => {
                tracing::debug!(target: "p2p", "Handshake completado con {}", address_str);
                if should_announce() {
                    // Fallo al anunciar no corta la conversación.
                    if stream.write_all(serialize(&self_announcement()).as_slice()).await.is_ok() {
                        tracing::debug!(target: "p2p", "Autoanuncio enviado a {}", address_str);
                    }
                }
                let getaddr_message = message::RawNetworkMessage::new(
                    Network::Bitcoin.magic(),
                    message::NetworkMessage::GetAddr,
                );
                stream
                    .write_all(serialize(&getaddr_message).as_slice())
                    .await
                    .context("Fallo al enviar 'getaddr'")?;
                getaddr_sent_at = Some(tokio::time::Instant::now());
            }
            message::NetworkMessage::Ping(nonce) => {
                let pong_message = message::RawNetworkMessage::new(
                    Network::Bitcoin.magic(),
                    message::NetworkMessage::Pong(*nonce),
                );
                stream
                    .write_all(serialize(&pong_message).as_slice())
                    .await
                    .context("Fallo al enviar 'pong'")?;
            }
            message::NetworkMessage::Addr(ref x) => {
                let total_entries = x.len();
                tracing::debug!(target: "p2p", "Recibido mensaje Addr con {} direcciones de {}", total_entries, address_str);

                const MAX_ADDR_ENTRIES: usize = 1000;
                if total_entries > MAX_ADDR_ENTRIES {
                    tracing::warn!(target: "p2p", "El mensaje Addr de {} contiene {} entradas (máximo permitido: {}); se ignoran {}.", address_str, total_entries, MAX_ADDR_ENTRIES, total_entries - MAX_ADDR_ENTRIES);
                }

                let mut nodes_to_insert: HashMap<String, crate::db::DiscoveredNode> =
                    HashMap::with_capacity(total_entries.min(MAX_ADDR_ENTRIES));

                for addr in x.iter().take(MAX_ADDR_ENTRIES) {
                    let type_addr = type_address(addr.1.address);
                    let services_str = addr.1.services.to_string();
                    if type_addr.address_type == "ipv4" || type_addr.address_type == "ipv6" {
                        let routable = match type_addr.address.parse::<IpAddr>() {
                            Ok(ip) => is_publicly_routable(ip),
                            Err(_) => false,
                        };
                        if addr.1.port == 0 || !routable {
                            tracing::debug!(target: "p2p", "Dirección no ruteable en Addr: {}:{} (anunciada por {}); se descarta.", type_addr.address, addr.1.port, address_str);
                            continue;
                        }
                    }

                    let node_to_store = crate::db::DiscoveredNode {
                        addr_type: type_addr.address_type,
                        addr_str: type_addr.address.clone(),
                        port: addr.1.port,
                        services: services_str,
                    };

                    nodes_to_insert.insert(type_addr.address, node_to_store);
                }

                if !nodes_to_insert.is_empty() {
                    let nodes_vec: Vec<_> = nodes_to_insert.into_values().collect();
                    if let Err(e) = db.batch_upsert_addrv2_nodes(&nodes_vec).await {
                        tracing::error!("Fallo al insertar por lotes {} nodos Addr: {}", nodes_vec.len(), e);
                    }
                }

                addr_messages_processed += 1;
                if total_entries > ADDR_REPLY_MIN_ENTRIES
                    || addr_messages_processed >= MAX_ADDR_MESSAGES
                {
                    break;
                }
            }
            message::NetworkMessage::AddrV2(ref addrv2_messages) => {
                tracing::debug!(target: "p2p", "Recibido AddrV2 ({} nodos) de {}", addrv2_messages.len(), address_str);

                // Mismo tope que `addr`: no se clonan más de 1000 entradas por mensaje.
                const MAX_ADDRV2_ENTRIES: usize = 1000;
                if addrv2_messages.len() > MAX_ADDRV2_ENTRIES {
                    tracing::warn!(target: "p2p", "El mensaje AddrV2 de {} contiene {} entradas (máximo permitido: {}); se ignoran {}.", address_str, addrv2_messages.len(), MAX_ADDRV2_ENTRIES, addrv2_messages.len() - MAX_ADDRV2_ENTRIES);
                }
                let messages_to_process: Vec<_> = addrv2_messages.iter().take(MAX_ADDRV2_ENTRIES).cloned().collect();

                let mut nodes_to_insert: HashMap<String, crate::db::DiscoveredNode> =
                    HashMap::with_capacity(messages_to_process.len());

                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("Time went backwards")
                    .as_secs() as u32;

                const FORTY_EIGHT_HOURS: u32 = 48 * 60 * 60;
                const TEN_MINUTES: u32 = 10 * 60;
                const MAX_FUTURE: u32 = 60 * 60;

                let mut filtered_count = 0;
                let mut future_count = 0;
                let mut attack_count = 0;
                let mut unroutable_count = 0;

                for entry in messages_to_process {
                    let node_time = entry.time;

                    if node_time > now + MAX_FUTURE {
                        tracing::debug!(target: "p2p",
                            "Descartando nodo con timestamp muy lejano en el futuro: {} (ahora: {})",
                            node_time, now);
                        attack_count += 1;
                        continue;
                    }

                    let effective_time = if node_time > now && node_time <= now + TEN_MINUTES {
                        future_count += 1;
                        now
                    } else {
                        node_time
                    };

                    if now.saturating_sub(effective_time) > FORTY_EIGHT_HOURS {
                        filtered_count += 1;
                        continue;
                    }

                    let (addr_type, addr_str) = match &entry.addr {
                        bitcoin::p2p::address::AddrV2::Ipv4(addr) => {
                            ("ipv4".to_string(), addr.to_string())
                        }
                        bitcoin::p2p::address::AddrV2::Ipv6(addr) => {
                            ("ipv6".to_string(), addr.to_string())
                        }
                        bitcoin::p2p::address::AddrV2::TorV2(bytes) => {
                            let mut spec = data_encoding::BASE32.specification();
                            spec.padding = None;
                            match spec.encoding() {
                                Ok(encoding) => {
                                    let addr = encoding.encode(bytes).to_lowercase() + ".onion";
                                    ("onionv2".to_string(), addr)
                                }
                                Err(e) => {
                                    tracing::error!(
                                        "Fallo al crear encoder Base32 para TorV2: {}",
                                        e
                                    );
                                    continue;
                                }
                            }
                        }
                        bitcoin::p2p::address::AddrV2::TorV3(bytes) => {
                            let addr_str = match build_torv3_address(bytes) {
                                Ok(addr) => addr,
                                Err(e) => {
                                    tracing::error!(
                                        "Fallo al construir la dirección TorV3: {}",
                                        e
                                    );
                                    continue;
                                }
                            };
                            ("onionv3".to_string(), addr_str)
                        }
                        bitcoin::p2p::address::AddrV2::I2p(bytes) => {
                            let mut spec = data_encoding::BASE32.specification();
                            spec.padding = None;
                            match spec.encoding() {
                                Ok(encoding) => {
                                    let addr =
                                        encoding.encode(bytes).to_lowercase() + ".b32.i2p";
                                    ("i2p".to_string(), addr)
                                }
                                Err(e) => {
                                    tracing::error!(
                                        "Fallo al crear encoder Base32 para I2P: {}",
                                        e
                                    );
                                    continue;
                                }
                            }
                        }
                        bitcoin::p2p::address::AddrV2::Cjdns(addr_bytes) => {
                            let ipv6_addr = std::net::Ipv6Addr::from(*addr_bytes);
                            ("cjdns".to_string(), ipv6_addr.to_string())
                        }
                        bitcoin::p2p::address::AddrV2::Unknown(network_id, bytes) => {
                            if *network_id == 0x07 && bytes.len() == 16 {
                                match <&[u8] as TryInto<[u8; 16]>>::try_into(bytes.as_slice()) {
                                    Ok(addr_bytes_16) => {
                                        let ipv6_addr = std::net::Ipv6Addr::from(addr_bytes_16);
                                        ("yggdrasil".to_string(), ipv6_addr.to_string())
                                    }
                                    Err(_) => {
                                        tracing::warn!("Recibido tipo Unknown (0x07) pero no son 16 bytes válidos.");
                                        continue;
                                    }
                                }
                            } else {
                                tracing::debug!("Recibido tipo de dirección AddrV2 desconocido o no soportado: ID={}, Longitud={}", network_id, bytes.len());
                                continue;
                            }
                        }
                    };

                    if addr_type == "ipv4" || addr_type == "ipv6" {
                        let routable = match addr_str.parse::<IpAddr>() {
                            Ok(ip) => is_publicly_routable(ip),
                            Err(_) => false,
                        };
                        if entry.port == 0 || !routable {
                            tracing::debug!(target: "p2p", "Dirección no ruteable en AddrV2: {} (puerto {}); se descarta.", addr_str, entry.port);
                            unroutable_count += 1;
                            continue;
                        }
                    }

                    let mut port_to_store = entry.port;
                    if port_to_store == 0 && (addr_type == "i2p" || addr_type == "onionv2") {
                        port_to_store = 8333;
                    }

                    let node_to_store = crate::db::DiscoveredNode {
                        addr_type,
                        addr_str: addr_str.clone(),
                        port: port_to_store,
                        services: entry.services.to_string(),
                    };

                    nodes_to_insert.insert(addr_str, node_to_store);

                    if filtered_count > 0 || future_count > 0 || attack_count > 0 || unroutable_count > 0 {
                        tracing::debug!(target: "p2p",
                        "AddrV2 filtrado: {} nodos aceptados, {} filtrados (>48h), {} normalizados (futuro cercano), {} rechazados (ataque/error), {} no ruteables",
                        nodes_to_insert.len(), filtered_count, future_count, attack_count, unroutable_count);
                    }
                }

                if !nodes_to_insert.is_empty() {
                    let nodes_vec: Vec<_> = nodes_to_insert.into_values().collect();
                    let chunk_size = 50;

                    for chunk in nodes_vec.chunks(chunk_size) {
                        let max_retries = 3;
                        let mut attempts = 0;
                        loop {
                            attempts += 1;
                            match db.batch_upsert_addrv2_nodes(chunk).await {
                                Ok(_) => break,
                                Err(e) => {
                                    if let Some(db_err) = e.downcast_ref::<sqlx::Error>() {
                                        if let sqlx::Error::Database(db_err_info) = db_err {
                                            if db_err_info
                                                .code()
                                                .map_or(false, |code| code == "40P01")
                                            {
                                                if attempts < max_retries {
                                                    tracing::warn!(target: "p2p", "Deadlock detectado en chunk upsert (intento {}/{}). Reintentando...", attempts, max_retries);
                                                    let delay =
                                                        tokio::time::Duration::from_millis(
                                                            rand::rng().random_range(100..=600),
                                                        );
                                                    tokio::time::sleep(delay).await;
                                                    continue;
                                                } else {
                                                    tracing::error!("Fallo en chunk upsert tras {} intentos (deadlock): {}", attempts, e);
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                    tracing::error!("Fallo irrecuperable en chunk upsert (AddrV2): {}", e);
                                    break;
                                }
                            }
                        }
                    }
                }

                addr_messages_processed += 1;
                if addrv2_messages.len() > ADDR_REPLY_MIN_ENTRIES
                    || addr_messages_processed >= MAX_ADDR_MESSAGES
                {
                    break;
                }
            }
            _ => {}
        }
    }

    Ok(())
}

/// A node that completed the handshake (sent its 'version') counts as a success
/// even if the conversation later errors or times out, so the crawler must not
/// also register a failure for it.
fn resolve_conversation_result(
    handshake_completed: &AtomicBool,
    result: Result<()>,
) -> Result<()> {
    match result {
        Ok(()) => Ok(()),
        Err(e) if handshake_completed.load(Ordering::Acquire) => {
            tracing::debug!(target: "p2p", "conversation ended after handshake: {}", e);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

pub async fn converse(db: &crate::db::Database, address: SocketAddr) -> Result<()> {
    let conversation_timeout = Duration::from_secs(60);
    let handshake_completed = Arc::new(AtomicBool::new(false));
    let handshake_for_task = handshake_completed.clone();

    let task = async move {
        let connect_timeout = Duration::from_secs(5);

        let connect_future = TcpStream::connect(&address);
        let mut stream = tokio::time::timeout(connect_timeout, connect_future)
            .await
            .context(format!("Timeout al conectar con {}", address))?
            .context(format!("Fallo al conectar con {}", address))?;

        let version_message = build_version_message(address)?;
        let first_message =
            message::RawNetworkMessage::new(Network::Bitcoin.magic(), version_message);
        stream
            .write_all(serialize(&first_message).as_slice())
            .await
            .context("Fallo al enviar el mensaje 'version'")?;

        tracing::debug!(target: "p2p", "Enviado mensaje 'version' a {}. Esperando respuesta...", address);

        handle_stream(db, address.to_string(), stream, handshake_for_task).await
    };

    let outcome = match tokio::time::timeout(conversation_timeout, task).await {
        Ok(result) => result,
        Err(_) => Err(anyhow::anyhow!(
            "Timeout global de la conversación con {}",
            address
        )),
    };

    resolve_conversation_result(&handshake_completed, outcome)
}

pub async fn converse_tor(db: &crate::db::Database, onion_address: &str, port: u16) -> Result<()> {
    let proxy_addr = tor_proxy_addr();
    let conversation_timeout = Duration::from_secs(60);
    let full_address = format!("{}:{}", onion_address, port);
    let full_address_clone = full_address.clone();
    let handshake_completed = Arc::new(AtomicBool::new(false));
    let handshake_for_task = handshake_completed.clone();

    let task = async move {
        let connect_timeout = Duration::from_secs(30);

        let connect_future = Socks5Stream::connect(proxy_addr, (onion_address, port));
        let mut stream = tokio::time::timeout(connect_timeout, connect_future)
            .await
            .context(format!("Timeout al conectar a {} vía Tor", full_address))?
            .context(format!("Fallo al conectar a {} vía Tor", full_address))?;

        let dummy_addr: SocketAddr = "0.0.0.0:0".parse().unwrap();
        let version_message = build_version_message(dummy_addr)?;
        let first_message =
            message::RawNetworkMessage::new(Network::Bitcoin.magic(), version_message);
        stream
            .write_all(serialize(&first_message).as_slice())
            .await
            .context(format!("Fallo al enviar 'version' a {}", full_address))?;
        handle_stream(db, full_address.clone(), stream, handshake_for_task).await
    };

    let outcome = match tokio::time::timeout(conversation_timeout, task).await {
        Ok(result) => result,
        Err(_) => Err(anyhow::anyhow!(
            "Timeout global de la conversación con {}",
            full_address_clone
        )),
    };

    resolve_conversation_result(&handshake_completed, outcome)
}

pub async fn converse_i2p(db: &crate::db::Database, onion_address: &str, port: u16) -> Result<()> {
    let proxy_addr = i2p_proxy_addr();
    let conversation_timeout = Duration::from_secs(60);
    let full_address = format!("{}:{}", onion_address, port);
    let full_address_clone = full_address.clone();
    let handshake_completed = Arc::new(AtomicBool::new(false));
    let handshake_for_task = handshake_completed.clone();

    let task = async move {
        let connect_timeout = Duration::from_secs(30);

        let connect_future = Socks5Stream::connect(proxy_addr, (onion_address, port));
        let mut stream = tokio::time::timeout(connect_timeout, connect_future)
            .await
            .context(format!("Timeout al conectar a {} vía I2P", full_address))?
            .context(format!("Fallo al conectar a {} vía I2P", full_address))?;

        let dummy_addr: SocketAddr = "0.0.0.0:0".parse().unwrap();
        let version_message = build_version_message(dummy_addr)?;
        let first_message =
            message::RawNetworkMessage::new(Network::Bitcoin.magic(), version_message);
        stream
            .write_all(serialize(&first_message).as_slice())
            .await
            .context(format!("Fallo al enviar 'version' a {}", full_address))?;
        handle_stream(db, full_address.clone(), stream, handshake_for_task).await
    };

    let outcome = match tokio::time::timeout(conversation_timeout, task).await {
        Ok(result) => result,
        Err(_) => Err(anyhow::anyhow!(
            "Timeout global de la conversación con {}",
            full_address_clone
        )),
    };

    resolve_conversation_result(&handshake_completed, outcome)
}

/// Lee un mensaje completo (encabezado + payload) de una conexión entrante.
/// Devuelve `None` al final del fichero y `Err` si el mensaje es inválido o
/// demasiado grande (protección DoS: los payloads de más de
/// `MAX_INBOUND_MESSAGE_BYTES` no se leen).
async fn read_peer_message(
    stream: &mut TcpStream,
) -> std::io::Result<Option<message::RawNetworkMessage>> {
    const MAX_INBOUND_MESSAGE_BYTES: usize = 1_000_000;

    let mut header = [0u8; 24];
    if stream.read_exact(&mut header).await.is_err() {
        return Ok(None);
    }

    let size_bytes: [u8; 4] = match header[16..20].try_into() {
        Ok(bytes) => bytes,
        Err(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "encabezado de mensaje inválido",
            ));
        }
    };
    let payload_size = u32::from_le_bytes(size_bytes) as usize;
    if payload_size > MAX_INBOUND_MESSAGE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "payload demasiado grande",
        ));
    }

    let mut payload = vec![0u8; payload_size];
    if stream.read_exact(&mut payload).await.is_err() {
        return Ok(None);
    }

    let mut full_message = Vec::with_capacity(24 + payload_size);
    full_message.extend_from_slice(&header);
    full_message.extend_from_slice(&payload);

    match deserialize::<message::RawNetworkMessage>(&full_message) {
        Ok(msg) => Ok(Some(msg)),
        Err(e) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
    }
}

/// `skip_db_info` es true en el modo escucha: el nodo solo tiene permiso de
/// lectura sobre bnetwork, así que no se actualiza con la info del par
/// entrante (record_inbound_peer sí se ejecuta igualmente).
pub async fn handle_connection(
    db: &crate::db::Database,
    mut stream: TcpStream,
    peer_addr: SocketAddr,
    skip_db_info: bool,
) -> Result<()> {
    let started = Instant::now();

    tracing::debug!(target: "p2p", "Esperando mensaje 'version' de {}", peer_addr);

    let mut header_buf = [0u8; 24];
    if let Err(_) =
        tokio::time::timeout(Duration::from_secs(30), stream.read_exact(&mut header_buf)).await
    {
        tracing::warn!(target: "p2p", "Timeout esperando el primer mensaje de {}. Cerrando.", peer_addr);
        return Ok(());
    }

    let payload_size = u32::from_le_bytes(header_buf[16..20].try_into()?) as usize;

    if payload_size > 1024 {
        tracing::warn!(target: "p2p", "El primer mensaje de {} tiene un payload de {} bytes. Demasiado grande. Descartando.", peer_addr, payload_size);
        return Ok(());
    }

    let mut payload_buf = vec![0u8; payload_size];
    if stream.read_exact(&mut payload_buf).await.is_err() {
        tracing::warn!(target: "p2p", "Fallo al leer payload desde {}. Cerrando.", peer_addr);
        return Ok(());
    }

    let full_message_buf = [&header_buf[..], &payload_buf[..]].concat();
    let reply: message::RawNetworkMessage = match deserialize(&full_message_buf) {
        Ok(msg) => msg,
        Err(e) => {
            tracing::warn!(target: "p2p", "Mensaje inválido recibido de {}: {} ({:?}). Ignorando.", peer_addr, e, e);
            return Err(
                anyhow::Error::from(e).context(format!("Mensaje inválido desde {}", peer_addr))
            );
        }
    };

    if let message::NetworkMessage::Version(version_msg) = reply.payload() {
        let soft = version_msg.user_agent.clone();
        let services = version_msg.services.to_string();
        let protocol_version = version_msg.version as i32;
        let start_height = version_msg.start_height;
        let relay = version_msg.relay;

        tracing::debug!(target: "p2p", "Recibido 'version' de {}: user_agent='{}'", peer_addr, soft);

        if !skip_db_info {
            db.update_inbound_node_info(
                peer_addr.to_string().as_str(),
                &soft,
                &services,
                protocol_version,
                start_height,
                relay,
            )
            .await?;
        }

        // Completar el handshake como en la conversación saliente: enviar
        // nuestro 'version' y el 'verack'.
        let version_wire =
            message::RawNetworkMessage::new(Network::Bitcoin.magic(), build_version_message(peer_addr)?);
        let verack_wire = message::RawNetworkMessage::new(
            Network::Bitcoin.magic(),
            message::NetworkMessage::Verack,
        );
        if stream.write_all(serialize(&version_wire).as_slice()).await.is_err()
            || stream.write_all(serialize(&verack_wire).as_slice()).await.is_err()
        {
            tracing::warn!(target: "p2p", "Fallo al enviar el handshake a {}. Cerrando.", peer_addr);
            return Ok(());
        }

        // Leer mensajes hasta 20 s: responder a los ping con pong, ignorar el
        // resto y anotar el comportamiento getaddr/inv/tx y la duración de la
        // conexión para estimar si el par es un crawler.
        let mut sent_getaddr = false;
        let mut sent_inv = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);

        loop {
            let now = tokio::time::Instant::now();
            if now >= deadline {
                break;
            }

            match tokio::time::timeout(deadline - now, read_peer_message(&mut stream)).await {
                Ok(Ok(Some(msg))) => match msg.payload() {
                    message::NetworkMessage::Ping(nonce) => {
                        let pong = message::RawNetworkMessage::new(
                            Network::Bitcoin.magic(),
                            message::NetworkMessage::Pong(*nonce),
                        );
                        if stream.write_all(serialize(&pong).as_slice()).await.is_err() {
                            break;
                        }
                    }
                    message::NetworkMessage::GetAddr => sent_getaddr = true,
                    message::NetworkMessage::Inv(_) | message::NetworkMessage::Tx(_) => {
                        sent_inv = true
                    }
                    _ => {}
                },
                Ok(Ok(None)) => break, // El par cerró la conexión.
                Ok(Err(_)) => break,   // Mensaje inválido o demasiado grande.
                Err(_) => break,       // Se agotó la ventana de 20 s.
            }
        }

        let duration_s = started.elapsed().as_secs() as i32;

        // Registrar el par entrante (IP, software, altura y comportamiento).
        crate::inbound::record_inbound_peer(
            db,
            peer_addr.ip(),
            &soft,
            &services,
            start_height,
            relay,
            sent_getaddr,
            sent_inv,
            duration_s,
        )
        .await;
    } else {
        tracing::debug!(target: "p2p", "El primer mensaje de {} no fue 'version', sino '{}'. Ignorando.", peer_addr, reply.command());
    }

    Ok(())
}

pub(crate) fn build_version_message(address: SocketAddr) -> Result<message::NetworkMessage> {
    let my_address = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(170, 75, 173, 236)), 8333);
    let services = ServiceFlags::NETWORK | ServiceFlags::WITNESS;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("El tiempo del sistema es anterior a la época UNIX. ¿Estás en un Delorean?")?
        .as_secs();

    let addr_recv = address::Address::new(&address, ServiceFlags::NONE);
    let addr_from = address::Address::new(&my_address, services);
    let nonce: u64 = rand::random();
    let user_agent = String::from("Crawly");
    let start_height: i32 = 0;

    Ok(message::NetworkMessage::Version(
        message_network::VersionMessage::new(
            services,
            timestamp as i64,
            addr_recv,
            addr_from,
            nonce,
            user_agent,
            start_height,
        ),
    ))
}

fn build_torv3_address(pubkey: &[u8; 32]) -> Result<String> {
    const VERSION: u8 = 0x03;
    const CHECKSUM_PREFIX: &[u8] = b".onion checksum";

    let mut hasher = Sha3_256::new();
    hasher.update(CHECKSUM_PREFIX);
    hasher.update(pubkey);
    hasher.update(&[VERSION]);

    let hash = hasher.finalize();
    let checksum: [u8; 2] = hash[..2]
        .try_into()
        .context("Fallo al truncar el checksum")?;

    let mut full_data = [0u8; 35];
    full_data[..32].copy_from_slice(pubkey);
    full_data[32..34].copy_from_slice(&checksum);
    full_data[34] = VERSION;

    let mut spec = data_encoding::BASE32.specification();
    spec.padding = None;
    let encoding = spec
        .encoding()
        .context("Fallo al crear el encoder BASE32")?;

    let address = encoding.encode(&full_data).to_lowercase();

    Ok(address + ".onion")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_result_passes_through() {
        let handshake = AtomicBool::new(false);
        assert!(resolve_conversation_result(&handshake, Ok(())).is_ok());
    }

    #[test]
    fn error_without_handshake_stays_error() {
        let handshake = AtomicBool::new(false);
        let result =
            resolve_conversation_result(&handshake, Err(anyhow::anyhow!("boom")));
        assert!(result.is_err());
    }

    #[test]
    fn error_after_handshake_becomes_ok() {
        let handshake = AtomicBool::new(true);
        let result =
            resolve_conversation_result(&handshake, Err(anyhow::anyhow!("boom")));
        assert!(result.is_ok());
    }
}
