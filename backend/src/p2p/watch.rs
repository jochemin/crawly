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
}
