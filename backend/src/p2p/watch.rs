//! Conexión de vigilancia: una conexión larga con un nodo Bitcoin que solo
//! escucha anuncios de bloques nuevos (inv de bloque y headers) para medir la
//! propagación. Nunca pide datos (ni getaddr, ni sendheaders, ni sendcmpct) y
//! nunca escribe en la base de datos: lo que ve lo manda por el canal.

use anyhow::{bail, Context, Result};
use bitcoin::consensus::{deserialize, serialize};
use bitcoin::p2p::message::{NetworkMessage, RawNetworkMessage};
use bitcoin::p2p::message_blockdata::Inventory;
use bitcoin::Network;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::Sender;
use tokio::time::Instant;
use tokio_socks::tcp::Socks5Stream;

const MAX_MESSAGE_BYTES: usize = 1_000_000;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);
const PING_EVERY: Duration = Duration::from_secs(120);
const IDLE_LIMIT: Duration = Duration::from_secs(20 * 60);

#[derive(Debug, Clone)]
pub struct WatchTarget {
    pub address: String,
    pub port: u16,
    /// "ipv4" | "ipv6" | "onionv3"
    pub network: String,
}

#[derive(Debug, Clone)]
pub struct SeenBlock {
    /// Hash en hexadecimal, en el orden de los exploradores de bloques.
    pub block_hash: String,
    /// "dirección:puerto"
    pub peer: String,
    pub network: String,
    /// User agent del par (de su 'version').
    pub software: Option<String>,
    pub at: chrono::DateTime<chrono::Utc>,
}

/// Abre la conexión, hace el handshake y escucha hasta que el par cierre,
/// pase 20 minutos sin recibir nada (Err) o el receptor del canal desaparezca (Ok).
pub async fn watch_peer(target: WatchTarget, tx: Sender<SeenBlock>) -> Result<()> {
    let peer = if target.network == "ipv6" {
        format!("[{}]:{}", target.address, target.port)
    } else {
        format!("{}:{}", target.address, target.port)
    };
    match target.network.as_str() {
        "ipv4" | "ipv6" => {
            let addr: SocketAddr = peer
                .parse()
                .with_context(|| format!("Dirección no válida para vigilar: {}", peer))?;
            let stream = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(addr))
                .await
                .with_context(|| format!("Timeout al conectar con {}", peer))?
                .with_context(|| format!("Fallo al conectar con {}", peer))?;
            run(stream, addr, &target, &peer, tx).await
        }
        "onionv3" => {
            let proxy = crate::p2p::tor_proxy_addr();
            let stream = tokio::time::timeout(
                Duration::from_secs(30),
                Socks5Stream::connect(proxy, (target.address.as_str(), target.port)),
            )
            .await
            .with_context(|| format!("Timeout al conectar por Tor con {}", peer))?
            .with_context(|| format!("Fallo al conectar por Tor con {}", peer))?;
            // Para el 'version' de un .onion no hay IP: se usa una vacía.
            let dummy = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), target.port);
            run(stream, dummy, &target, &peer, tx).await
        }
        other => bail!("Red no soportada para vigilar: {}", other),
    }
}

async fn run<S>(
    mut stream: S,
    addr: SocketAddr,
    target: &WatchTarget,
    peer: &str,
    tx: Sender<SeenBlock>,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let software = tokio::time::timeout(HANDSHAKE_TIMEOUT, handshake(&mut stream, addr))
        .await
        .with_context(|| format!("Handshake de vigilancia con {} sin terminar en 30 s", peer))??;
    tracing::debug!(target: "p2p", "Vigilando bloques en {} ({:?})", peer, software);

    let mut last_rx = Instant::now();
    let mut ping = tokio::time::interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    loop {
        let idle_left = IDLE_LIMIT.saturating_sub(last_rx.elapsed());
        tokio::select! {
            _ = ping.tick() => {
                send(&mut stream, NetworkMessage::Ping(rand::random())).await
                    .with_context(|| format!("Fallo al enviar ping a {}", peer))?;
            }
            _ = tokio::time::sleep(idle_left) => {
                bail!("{} lleva 20 minutos sin enviar nada", peer);
            }
            msg = read_message(&mut stream) => {
                let msg = msg.with_context(|| format!("Fallo al leer de {}", peer))?;
                let Some(msg) = msg else { bail!("{} cerró la conexión", peer) };
                let at = chrono::Utc::now();
                last_rx = Instant::now();
                if let NetworkMessage::Ping(n) = msg.payload() {
                    send(&mut stream, NetworkMessage::Pong(*n)).await
                        .with_context(|| format!("Fallo al enviar pong a {}", peer))?;
                    continue;
                }
                for block_hash in block_hashes_from(msg.payload()) {
                    let seen = SeenBlock {
                        block_hash,
                        peer: peer.to_string(),
                        network: target.network.clone(),
                        software: software.clone(),
                        at,
                    };
                    if tx.send(seen).await.is_err() {
                        return Ok(());
                    }
                }
            }
        }
    }
}

/// version → (su version) → verack → (su verack). Devuelve su user agent.
async fn handshake<S>(stream: &mut S, addr: SocketAddr) -> Result<Option<String>>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    send(stream, crate::p2p::build_version_message(addr)?).await?;
    let mut software = None;
    let mut got_version = false;
    loop {
        let Some(msg) = read_message(stream).await? else {
            bail!("conexión cerrada durante el handshake");
        };
        match msg.payload() {
            NetworkMessage::Version(v) => {
                software = Some(v.user_agent.clone());
                got_version = true;
                send(stream, NetworkMessage::Verack).await?;
            }
            NetworkMessage::Verack if got_version => return Ok(software),
            NetworkMessage::Verack => {}
            NetworkMessage::Ping(n) => send(stream, NetworkMessage::Pong(*n)).await?,
            _ => {}
        }
    }
}

async fn send<S: AsyncWrite + Unpin>(stream: &mut S, payload: NetworkMessage) -> Result<()> {
    let raw = RawNetworkMessage::new(Network::Bitcoin.magic(), payload);
    stream.write_all(&serialize(&raw)).await?;
    Ok(())
}

/// Copia genérica de read_peer_message (mismo límite de 1 MB). Ok(None) = cerrada.
async fn read_message<S: AsyncRead + Unpin>(stream: &mut S) -> Result<Option<RawNetworkMessage>> {
    let mut header = [0u8; 24];
    if stream.read_exact(&mut header).await.is_err() {
        return Ok(None);
    }
    let size = u32::from_le_bytes([header[16], header[17], header[18], header[19]]) as usize;
    if size > MAX_MESSAGE_BYTES {
        bail!("mensaje demasiado grande ({} bytes)", size);
    }
    let mut full = Vec::with_capacity(24 + size);
    full.extend_from_slice(&header);
    full.resize(24 + size, 0);
    if stream.read_exact(&mut full[24..]).await.is_err() {
        return Ok(None);
    }
    // Mensajes que esta versión de rust-bitcoin no entiende se ignoran.
    match deserialize::<RawNetworkMessage>(&full) {
        Ok(m) => Ok(Some(m)),
        Err(_) => Ok(Some(RawNetworkMessage::new(
            Network::Bitcoin.magic(),
            NetworkMessage::Unknown {
                command: bitcoin::p2p::message::CommandString::try_from_static("unknown")
                    .expect("comando válido"),
                payload: Vec::new(),
            },
        ))),
    }
}

/// Hashes de bloque anunciados en un mensaje (inv de bloque o headers).
fn block_hashes_from(msg: &NetworkMessage) -> Vec<String> {
    match msg {
        NetworkMessage::Inv(items) => items
            .iter()
            .filter_map(|i| match i {
                Inventory::Block(h) | Inventory::WitnessBlock(h) => Some(h.to_string()),
                _ => None,
            })
            .collect(),
        NetworkMessage::Headers(headers) => {
            headers.iter().map(|h| h.block_hash().to_string()).collect()
        }
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Gestor: mantiene N conexiones de vigilancia y guarda los anuncios.
// ---------------------------------------------------------------------------

use std::collections::{HashMap, VecDeque};
use std::convert::TryFrom;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const REFILL_EVERY: Duration = Duration::from_secs(5 * 60);
const FAILED_BACKOFF: Duration = Duration::from_secs(60 * 60);
const DEDUP_WINDOW: Duration = Duration::from_secs(2 * 60 * 60);
const FLUSH_EVERY: Duration = Duration::from_secs(5);
const FLUSH_ROWS: usize = 500;
const MAX_BUFFER: usize = 20_000;

/// Reparto por red: 60 % IPv4, 20 % IPv6, 20 % Tor (redondeo hacia abajo; el resto a IPv4).
fn split_targets(total: usize) -> [(&'static str, usize); 3] {
    let v6 = total * 20 / 100;
    let onion = total * 20 / 100;
    [("ipv4", total - v6 - onion), ("ipv6", v6), ("onionv3", onion)]
}

fn peer_key(t: &WatchTarget) -> String {
    if t.network == "ipv6" {
        format!("[{}]:{}", t.address, t.port)
    } else {
        format!("{}:{}", t.address, t.port)
    }
}

/// Tarea de fondo (CRAWLY_WATCH_PEERS). Con total 0 no hace nada.
pub async fn run_watch_task(db: crate::db::Database, total: usize) {
    if total == 0 {
        return;
    }
    let targets = split_targets(total);
    tracing::info!("[Vigilancia] {} conexiones de vigilancia de bloques: {:?}", total, targets);

    // "dirección:puerto" -> red, de las conexiones abiertas.
    let open: Arc<Mutex<HashMap<String, &'static str>>> = Arc::new(Mutex::new(HashMap::new()));
    let failed: Arc<Mutex<HashMap<String, Instant>>> = Arc::new(Mutex::new(HashMap::new()));
    let (tx, rx) = tokio::sync::mpsc::channel::<SeenBlock>(10_000);
    let stored = Arc::new(AtomicU64::new(0));

    tokio::spawn(collect(db.clone(), rx, stored.clone()));

    let mut refill = tokio::time::interval(REFILL_EVERY);
    let hour = Duration::from_secs(3600);
    let mut report = tokio::time::interval_at(Instant::now() + hour, hour);
    loop {
        tokio::select! {
            _ = refill.tick() => {
                failed.lock().unwrap().retain(|_, t| t.elapsed() < FAILED_BACKOFF);
                for (network, target) in targets {
                    let have = open.lock().unwrap().values().filter(|n| **n == network).count();
                    if have >= target {
                        continue;
                    }
                    let missing = target - have;
                    let candidates = match db.select_watch_peers(network, (missing * 2) as i64).await {
                        Ok(c) => c,
                        Err(e) => {
                            tracing::warn!("[Vigilancia] No se pudieron elegir pares {}: {:#}", network, e);
                            continue;
                        }
                    };
                    let mut started = 0;
                    for (address, port, _soft) in candidates {
                        if started >= missing {
                            break;
                        }
                        let Ok(port) = u16::try_from(port) else { continue };
                        let wt = WatchTarget { address, port, network: network.to_string() };
                        let key = peer_key(&wt);
                        {
                            let mut o = open.lock().unwrap();
                            if o.contains_key(&key) || failed.lock().unwrap().contains_key(&key) {
                                continue;
                            }
                            o.insert(key.clone(), network);
                        }
                        started += 1;
                        let (open, failed, tx) = (open.clone(), failed.clone(), tx.clone());
                        tokio::spawn(async move {
                            let res = watch_peer(wt, tx).await;
                            open.lock().unwrap().remove(&key);
                            if let Err(e) = res {
                                tracing::debug!(target: "p2p", "[Vigilancia] {} terminó: {:#}", key, e);
                                failed.lock().unwrap().insert(key, Instant::now());
                            }
                        });
                    }
                }
            }
            _ = report.tick() => {
                let (v4, v6, onion) = {
                    let o = open.lock().unwrap();
                    let c = |n: &str| o.values().filter(|v| **v == n).count();
                    (c("ipv4"), c("ipv6"), c("onionv3"))
                };
                tracing::info!(
                    "[Vigilancia] Abiertas: ipv4={}, ipv6={}, onionv3={}; anuncios guardados en la última hora: {}",
                    v4, v6, onion, stored.swap(0, Ordering::Relaxed)
                );
            }
        }
    }
}

/// Recoge lo que ven las conexiones, quita repetidos (hash, par) de las últimas
/// 2 h y guarda por lotes cada 5 s o cada 500 filas. Si la BD falla, conserva el
/// búfer (máx. 20 000 filas, descartando las más antiguas) y reintenta.
async fn collect(
    db: crate::db::Database,
    mut rx: tokio::sync::mpsc::Receiver<SeenBlock>,
    stored: Arc<AtomicU64>,
) {
    let vantage = crate::inbound::vantage().to_string();
    let mut seen: HashMap<(String, String), Instant> = HashMap::new();
    let mut buffer: VecDeque<crate::db::BlockAnnouncement> = VecDeque::new();
    let mut flush = tokio::time::interval(FLUSH_EVERY);
    let mut prune = tokio::time::interval(Duration::from_secs(600));
    loop {
        tokio::select! {
            msg = rx.recv() => {
                let Some(s) = msg else { break };
                let k = (s.block_hash.clone(), s.peer.clone());
                if seen.contains_key(&k) {
                    continue;
                }
                seen.insert(k, Instant::now());
                buffer.push_back(crate::db::BlockAnnouncement {
                    block_hash: s.block_hash,
                    vantage: vantage.clone(),
                    peer: s.peer,
                    network: s.network,
                    software: s.software,
                    announced_at: s.at,
                });
                while buffer.len() > MAX_BUFFER {
                    buffer.pop_front();
                }
                if buffer.len() >= FLUSH_ROWS {
                    store(&db, &mut buffer, &stored).await;
                }
            }
            _ = flush.tick() => store(&db, &mut buffer, &stored).await,
            _ = prune.tick() => seen.retain(|_, t| t.elapsed() < DEDUP_WINDOW),
        }
    }
}

async fn store(
    db: &crate::db::Database,
    buffer: &mut VecDeque<crate::db::BlockAnnouncement>,
    stored: &AtomicU64,
) {
    if buffer.is_empty() {
        return;
    }
    let rows: Vec<_> = buffer.make_contiguous().to_vec();
    match db.insert_block_announcements(&rows).await {
        Ok(n) => {
            buffer.clear();
            stored.fetch_add(n, Ordering::Relaxed);
        }
        Err(e) => tracing::warn!(
            "[Vigilancia] No se pudieron guardar {} anuncios (se reintentará): {:#}",
            rows.len(),
            e
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::blockdata::constants::genesis_block;
    use bitcoin::hashes::Hash;
    use bitcoin::{BlockHash, Txid};

    #[test]
    fn inv_solo_cuenta_bloques() {
        let a = BlockHash::from_byte_array([1; 32]);
        let b = BlockHash::from_byte_array([2; 32]);
        let msg = NetworkMessage::Inv(vec![
            Inventory::Block(a),
            Inventory::WitnessBlock(b),
            Inventory::Transaction(Txid::from_byte_array([3; 32])),
        ]);
        assert_eq!(block_hashes_from(&msg), vec![a.to_string(), b.to_string()]);
    }

    #[test]
    fn headers_dan_sus_hashes() {
        let g = genesis_block(Network::Bitcoin).header;
        let mut h2 = g;
        h2.nonce += 1;
        let out = block_hashes_from(&NetworkMessage::Headers(vec![g, h2]));
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f");
        assert_eq!(out[1], h2.block_hash().to_string());
    }

    #[test]
    fn ping_no_da_nada() {
        assert!(block_hashes_from(&NetworkMessage::Ping(7)).is_empty());
    }

    #[test]
    fn reparto_por_red() {
        assert_eq!(split_targets(100), [("ipv4", 60), ("ipv6", 20), ("onionv3", 20)]);
        assert_eq!(split_targets(7), [("ipv4", 5), ("ipv6", 1), ("onionv3", 1)]);
        assert_eq!(split_targets(0), [("ipv4", 0), ("ipv6", 0), ("onionv3", 0)]);
    }
}
