extern crate bitcoin;
extern crate data_encoding;
extern crate hex;
extern crate reqwest;
extern crate serde_json;

use std::net::{Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpStream;

use arc_swap::ArcSwap;
use maxminddb::{geoip2, Reader};
use serde_json::json;
use std::collections::BTreeMap;
use std::net::IpAddr;
#[derive(Clone)]
pub struct TypeAddress {
    pub address_type: String,
    pub address: String,
}

#[derive(Debug, Clone, Default)]
pub struct GeoIpInfo {
    pub country: String,
    pub city: String,
    pub latitude: f32,
    pub longitude: f32,
}

#[derive(Debug, Clone, Default)]
pub struct AsnInfo {
    pub isp: String,
    pub asn: u32,
}

pub fn first_nodes() -> Vec<SocketAddr> {
    let mut first_nodes = Vec::new();
    let seeds = vec![
        "seed.bitcoin.sipa.be:8333",
        "dnsseed.bluematt.me:8333",
        "dnsseed.bitcoin.dashjr.org:8333",
        "seed.bitcoinstats.com:8333",
        "seed.bitcoin.jonasschnelli.ch:8333",
        "seed.btc.petertodd.org:8333",
        "seed.bitcoin.sprovoost.nl:8333",
        "seed.bitcoin.sprovoost.nl:8333",
        "dnsseed.emzy.de:8333",
        "seed.bitcoin.wiz.biz:8333",
    ];
    for seed in seeds {
        let server_details = seed;
        let server: Vec<_> = server_details
            .to_socket_addrs()
            .expect("Unable to resolve domain")
            .collect();
        first_nodes.push(server);
    }
    let flatten_nodes = first_nodes
        .into_iter()
        .flatten()
        .collect::<Vec<SocketAddr>>();
    return flatten_nodes;
}

pub async fn scan_port_addr(addr: SocketAddr) -> bool {
    let timeout = Duration::from_secs(1);

    match tokio::time::timeout(timeout, TcpStream::connect(&addr)).await {
        Ok(Ok(_)) => true,
        _ => false,
    }
}

pub fn type_address(addr: [u16; 8]) -> TypeAddress {
    let ipv6 = Ipv6Addr::from(addr);
    let onion = "fd87:d87e:eb43".to_string();
    match ipv6.to_ipv4() {
        Some(ip) => {
            return TypeAddress {
                address_type: "ipv4".to_string(),
                address: ip.to_string(),
            }
        }
        None => {
            if ipv6.to_string().contains(&onion) {
                return TypeAddress {
                    address_type: "onionV2".to_string(),
                    address: ipv6_to_onion(ipv6.to_string()),
                };
            } else {
                return TypeAddress {
                    address_type: "ipv6".to_string(),
                    address: ipv6.to_string(),
                };
            }
        }
    }
}

pub fn ipv6_to_onion(ipv6: String) -> String {
    let mut step1: Vec<_> = ipv6.split(":").collect();
    let _step2: Vec<_> = step1.drain(0..3).collect();
    let mut step3: String = "".to_string();
    for hextect in step1.iter_mut() {
        if hextect.len() != 4 {
            let good_hextect: String = format!("{:0>4}", hextect);
            step3 = step3 + &good_hextect;
        } else {
            step3 = step3 + &hextect.to_string();
        }
    }
    let encode = hex::decode(step3.as_bytes()).unwrap();
    let encode1 = data_encoding::BASE32.encode(&encode).to_lowercase() + ".onion";
    return encode1;
}

/// Returns true only if the address can be publicly routed from the internet.
/// Rejects loopback, private, link-local, CGNAT, documentation, benchmarking,
/// multicast and reserved ranges (IPv4 and IPv6), including IPv4-mapped and
/// IPv4-compatible addresses whose embedded IPv4 part is not routable.
pub fn is_publicly_routable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            if o[0] == 0 {
                return false; // 0.0.0.0/8 "this network"
            }
            if o[0] == 127 {
                return false; // 127.0.0.0/8 loopback
            }
            if o[0] == 10 {
                return false; // 10.0.0.0/8 private
            }
            if o[0] == 172 && (o[1] & 0xF0) == 16 {
                return false; // 172.16.0.0/12 private
            }
            if o[0] == 192 && o[1] == 168 {
                return false; // 192.168.0.0/16 private
            }
            if o[0] == 169 && o[1] == 254 {
                return false; // 169.254.0.0/16 link-local
            }
            if o[0] == 100 && (o[1] & 0xC0) == 64 {
                return false; // 100.64.0.0/10 CGNAT
            }
            if o[0] == 198 && (o[1] & 0xFE) == 18 {
                return false; // 198.18.0.0/15 benchmarking
            }
            if o[0] == 192 && o[1] == 0 && o[2] == 0 {
                return false; // 192.0.0.0/24 IETF protocol assignments
            }
            if o[0] == 192 && o[1] == 0 && o[2] == 2 {
                return false; // 192.0.2.0/24 documentation (TEST-NET-1)
            }
            if o[0] == 198 && o[1] == 51 && o[2] == 100 {
                return false; // 198.51.100.0/24 documentation (TEST-NET-2)
            }
            if o[0] == 203 && o[1] == 0 && o[2] == 113 {
                return false; // 203.0.113.0/24 documentation (TEST-NET-3)
            }
            if (o[0] & 0xF0) == 224 {
                return false; // 224.0.0.0/4 multicast
            }
            if (o[0] & 0xF0) == 240 {
                return false; // 240.0.0.0/4 reserved (includes 255.255.255.255 broadcast)
            }
            true
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            if s.iter().all(|&seg| seg == 0) {
                return false; // :: unspecified
            }
            if s[0..7].iter().all(|&seg| seg == 0) && s[7] == 1 {
                return false; // ::1 loopback
            }
            if (s[0] & 0xFE00) == 0xFC00 {
                return false; // fc00::/7 unique local
            }
            if (s[0] & 0xFFC0) == 0xFE80 {
                return false; // fe80::/10 link-local
            }
            if (s[0] & 0xFF00) == 0xFF00 {
                return false; // ff00::/8 multicast
            }
            if s[0] == 0x2001 && s[1] == 0x0DB8 {
                return false; // 2001:db8::/32 documentation
            }
            if s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0 {
                return false; // 100::/64 discard-only
            }
            if s[0] == 0x0064 && s[1] == 0xFF9B && s[2] == 0x0001 {
                return false; // 64:ff9b:1::/48 NAT64 de uso local
            }
            if (s[0] == 0x0064 && s[1] == 0xFF9B && s[2..6].iter().all(|&seg| seg == 0))
                || s[0] == 0x2002
            {
                // 64:ff9b::/96 (NAT64) y 2002::/16 (6to4) llevan una IPv4 dentro:
                // se decide por ella (si no, sirven para llegar a redes privadas).
                let (hi, lo) = if s[0] == 0x2002 { (s[1], s[2]) } else { (s[6], s[7]) };
                let embedded = [(hi >> 8) as u8, (hi & 0xFF) as u8, (lo >> 8) as u8, (lo & 0xFF) as u8];
                return is_publicly_routable(IpAddr::V4(std::net::Ipv4Addr::from(embedded)));
            }
            if s[0..5].iter().all(|&seg| seg == 0) && (s[5] == 0 || s[5] == 0xFFFF) {
                // ::ffff:0:0/96 (IPv4-mapped) or ::/96 (IPv4-compatible):
                // routability is decided by the embedded IPv4 address.
                let embedded = [
                    (s[6] >> 8) as u8,
                    (s[6] & 0xFF) as u8,
                    (s[7] >> 8) as u8,
                    (s[7] & 0xFF) as u8,
                ];
                return is_publicly_routable(IpAddr::V4(std::net::Ipv4Addr::from(embedded)));
            }
            true
        }
    }
}

/// Ruta desde la que los lectores GeoIP cargan sus archivos mmdb. La tarea de
/// actualización usa esta misma ruta para escribir, de modo que ambos lados
/// apuntan siempre al mismo archivo.
pub fn get_geoip_db_path(filename: &str) -> anyhow::Result<std::path::PathBuf> {
    let mut path = std::env::current_dir()?;
    path.push("database");
    path.push(filename);
    Ok(path)
}

#[derive(Clone)]
pub struct GeoIpReader {
    reader: Arc<ArcSwap<Reader<Vec<u8>>>>,
}

impl GeoIpReader {
    pub fn new() -> anyhow::Result<Self> {
        let path = get_geoip_db_path("GeoLite2-City.mmdb")?;
        let reader = Reader::open_readfile(path)?;
        Ok(Self {
            reader: Arc::new(ArcSwap::from(Arc::new(reader))),
        })
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<GeoIpInfo> {
        let reader_guard = self.reader.load();

        let lookup_result: Option<geoip2::City> = reader_guard.lookup(ip).ok().flatten();

        lookup_result.map(|geo_data| {
            let country = geo_data
                .country
                .and_then(|c| c.iso_code)
                .unwrap_or("")
                .to_string();
            let city = geo_data
                .city
                .and_then(|c| c.names.and_then(|mut n| n.remove("en")))
                .unwrap_or("")
                .to_string();
            let latitude = geo_data
                .location
                .as_ref()
                .and_then(|l| l.latitude)
                .unwrap_or(0.0) as f32;
            let longitude = geo_data
                .location
                .as_ref()
                .and_then(|l| l.longitude)
                .unwrap_or(0.0) as f32;

            GeoIpInfo {
                country,
                city,
                latitude,
                longitude,
            }
        })
    }

    pub fn reload(&self) -> anyhow::Result<()> {
        let path = get_geoip_db_path("GeoLite2-City.mmdb")?;
        tracing::info!(
            "[Mantenimiento] Recargando GeoIP-City desde {}",
            path.display()
        );
        let new_reader = Reader::open_readfile(path)?;
        self.reader.store(Arc::new(new_reader));
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn nat64_y_6to4_se_deciden_por_la_ipv4_interna() {
        let p = |s: &str| is_publicly_routable(s.parse().unwrap());
        assert!(!p("64:ff9b::a2a:1")); // 10.42.0.1
        assert!(!p("64:ff9b::7f00:1")); // 127.0.0.1
        assert!(p("64:ff9b::808:808")); // 8.8.8.8
        assert!(!p("64:ff9b:1::1"));
        assert!(!p("2002:7f00:1::")); // 127.0.0.1
        assert!(!p("2002:c0a8:101::1")); // 192.168.1.1
        assert!(p("2002:808:808::1")); // 8.8.8.8
        assert!(p("2a01:4f9:3080:1729::2"));
    }
    use super::is_publicly_routable;
    use std::net::{IpAddr, Ipv4Addr};

    fn v4(o1: u8, o2: u8, o3: u8, o4: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(o1, o2, o3, o4))
    }

    fn v6(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn ipv4_routable() {
        assert!(is_publicly_routable(v4(8, 8, 8, 8)));
        assert!(is_publicly_routable(v4(1, 1, 1, 1)));
        assert!(is_publicly_routable(v4(172, 15, 0, 1))); // just outside 172.16.0.0/12
        assert!(is_publicly_routable(v4(172, 32, 0, 1))); // just outside 172.16.0.0/12
        assert!(is_publicly_routable(v4(100, 128, 0, 1))); // just outside 100.64.0.0/10
        assert!(is_publicly_routable(v4(198, 20, 0, 1))); // just outside 198.18.0.0/15
        assert!(is_publicly_routable(v4(192, 1, 1, 1)));
    }

    #[test]
    fn ipv4_not_routable() {
        assert!(!is_publicly_routable(v4(0, 0, 0, 0)));
        assert!(!is_publicly_routable(v4(0, 1, 2, 3))); // 0.0.0.0/8
        assert!(!is_publicly_routable(v4(127, 0, 0, 1))); // loopback
        assert!(!is_publicly_routable(v4(127, 255, 255, 255)));
        assert!(!is_publicly_routable(v4(10, 0, 0, 1))); // private
        assert!(!is_publicly_routable(v4(172, 16, 0, 1)));
        assert!(!is_publicly_routable(v4(172, 31, 255, 255)));
        assert!(!is_publicly_routable(v4(192, 168, 1, 1)));
        assert!(!is_publicly_routable(v4(169, 254, 10, 1))); // link-local
        assert!(!is_publicly_routable(v4(100, 64, 0, 1))); // CGNAT
        assert!(!is_publicly_routable(v4(100, 127, 255, 254)));
        assert!(!is_publicly_routable(v4(192, 0, 0, 1))); // 192.0.0.0/24
        assert!(!is_publicly_routable(v4(192, 0, 2, 1))); // TEST-NET-1
        assert!(!is_publicly_routable(v4(198, 18, 0, 1))); // benchmarking
        assert!(!is_publicly_routable(v4(198, 51, 100, 1))); // TEST-NET-2
        assert!(!is_publicly_routable(v4(203, 0, 113, 1))); // TEST-NET-3
        assert!(!is_publicly_routable(v4(224, 0, 0, 1))); // multicast
        assert!(!is_publicly_routable(v4(239, 255, 255, 255)));
        assert!(!is_publicly_routable(v4(240, 0, 0, 1))); // reserved
        assert!(!is_publicly_routable(v4(255, 255, 255, 255))); // broadcast
    }

    #[test]
    fn ipv6_routable() {
        assert!(is_publicly_routable(v6("2001:4860:4860::8888")));
        assert!(is_publicly_routable(v6("2606:4700:4700::1111")));
        assert!(is_publicly_routable(v6("2a00:1450:4001::200e")));
        assert!(is_publicly_routable(v6("::ffff:8.8.8.8"))); // mapped, embedded v4 routable
    }

    #[test]
    fn ipv6_not_routable() {
        assert!(!is_publicly_routable(v6("::")));
        assert!(!is_publicly_routable(v6("::1"))); // loopback
        assert!(!is_publicly_routable(v6("fc00::1"))); // unique local
        assert!(!is_publicly_routable(v6("fd12:3456:789a::1")));
        assert!(!is_publicly_routable(v6("fe80::1"))); // link-local
        assert!(!is_publicly_routable(v6("ff02::1"))); // multicast
        assert!(!is_publicly_routable(v6("2001:db8::1"))); // documentation
        assert!(!is_publicly_routable(v6("100::1"))); // discard-only
        assert!(!is_publicly_routable(v6("::ffff:127.0.0.1"))); // mapped, embedded v4 loopback
        assert!(!is_publicly_routable(v6("::ffff:192.168.1.1"))); // mapped, embedded v4 private
        assert!(!is_publicly_routable(v6("::192.168.0.1"))); // IPv4-compatible, embedded v4 private
    }
}

#[derive(Clone)]
pub struct GeoIpAsnReader {
    reader: Arc<ArcSwap<Reader<Vec<u8>>>>,
}

impl GeoIpAsnReader {
    pub fn new() -> anyhow::Result<Self> {
        let path = get_geoip_db_path("GeoLite2-ASN.mmdb")?;
        let reader = Reader::open_readfile(path)?;
        Ok(Self {
            reader: Arc::new(ArcSwap::from(Arc::new(reader))),
        })
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<AsnInfo> {
        let reader_guard = self.reader.load();
        let lookup_result: Option<geoip2::Asn> = reader_guard.lookup(ip).ok().flatten();

        lookup_result.map(|asn_data| {
            let isp = asn_data
                .autonomous_system_organization
                .unwrap_or("")
                .to_string();
            let asn = asn_data.autonomous_system_number.unwrap_or(0);

            AsnInfo { isp, asn }
        })
    }

    pub fn reload(&self) -> anyhow::Result<()> {
        let path = get_geoip_db_path("GeoLite2-ASN.mmdb")?;
        tracing::info!(
            "[Mantenimiento] Recargando GeoIP-ASN desde {}",
            path.display()
        );
        let new_reader = Reader::open_readfile(path)?;
        self.reader.store(Arc::new(new_reader));
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedAgent {
    pub client: String,
    pub version: String,
    pub major: Option<u32>,
}

/// Quita el comentario entre paréntesis de una versión, p. ej.
/// "29.1.0(comment)" -> "29.1.0".
fn strip_version_comment(version: &str) -> &str {
    match version.find('(') {
        Some(idx) => version[..idx].trim(),
        None => version.trim(),
    }
}

/// Número principal de una versión. En Bitcoin Core las versiones 0.x se
/// numeran por su segundo componente (0.21.1 -> 21); el resto usa el primero.
fn version_major(client: &str, version: &str) -> Option<u32> {
    let parts: Vec<&str> = version
        .split('.')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let first = parts.first()?.parse::<u32>().ok()?;
    if client == "Bitcoin Core" && first == 0 && parts.len() > 1 {
        return parts[1].parse::<u32>().ok();
    }
    Some(first)
}

/// Analiza el user agent de un nodo de Bitcoin (p. ej. "/Satoshi:30.0.0/" o
/// "/Satoshi:28.1.0/Knots:20250305/"). Un user agent vacío o sin segmentos
/// reconocibles se reporta como cliente "Unknown".
pub fn parse_user_agent(ua: &str) -> ParsedAgent {
    let mut satoshi: Option<String> = None;
    let mut knots: Option<String> = None;
    let mut other: Option<(&str, String)> = None;

    for segment in ua.split('/') {
        let (name, rest) = match segment.trim().split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let version = strip_version_comment(rest).to_string();
        match name {
            "Satoshi" => satoshi = Some(version),
            "Knots" => knots = Some(version),
            _ => {
                if other.is_none() {
                    other = Some((name, version));
                }
            }
        }
    }

    let (client, version) = match (&satoshi, &knots) {
        // Knots siempre se etiqueta como "Bitcoin Knots"; si además trae la
        // versión de Satoshi, esa es la que se reporta.
        (Some(core_version), Some(_)) => ("Bitcoin Knots", core_version.clone()),
        (Some(core_version), None) => ("Bitcoin Core", core_version.clone()),
        (None, Some(knots_version)) => ("Bitcoin Knots", knots_version.clone()),
        (None, None) => match other {
            Some((name, version)) => {
                let major = version_major(name, &version);
                return ParsedAgent {
                    client: name.to_string(),
                    version,
                    major,
                };
            }
            None => {
                return ParsedAgent {
                    client: "Unknown".to_string(),
                    version: String::new(),
                    major: None,
                };
            }
        },
    };

    let major = version_major(client, &version);
    ParsedAgent {
        client: client.to_string(),
        version,
        major,
    }
}

/// Traduce una búsqueda del usuario (p. ej. "Bitcoin Core" o "Knots 29") a
/// patrones ILIKE sobre la columna `soft`, que guarda el user agent crudo
/// (p. ej. "/Satoshi:31.1.0/" o "/Satoshi:29.3.0/Knots:20260507/").
///
/// Devuelve `(patrón que soft DEBE coincidir, patrón opcional con el que NO
/// debe coincidir)`, o `None` si la consulta no nombra un cliente conocido.
/// La versión solo admite dígitos y puntos, así ningún comodín ajeno llega
/// nunca a los patrones.
pub fn soft_search_patterns(query: &str) -> Option<(String, Option<String>)> {
    let trimmed = query.trim().to_lowercase();
    if trimmed.is_empty() {
        return None;
    }

    let mut saw_core = false;
    let mut saw_knots = false;
    let mut version: Option<String> = None;

    for token in trimmed.split_whitespace() {
        match token {
            // "bitcoin" sola no identifica un cliente; solo acompaña al
            // nombre ("bitcoin core", "bitcoin knots").
            "bitcoin" => {}
            "core" | "satoshi" => saw_core = true,
            "knots" => saw_knots = true,
            _ => {
                // Cualquier token restante debe ser la versión (dígitos y
                // puntos); si no, la consulta no es un nombre de cliente.
                if version.is_some()
                    || !token
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.')
                    || !token.chars().any(|c| c.is_ascii_digit())
                {
                    return None;
                }
                version = Some(token.to_string());
            }
        }
    }

    // Knots es más específico que Core: si aparece, gana aunque también se
    // haya mencionado "core".
    match (saw_core, saw_knots) {
        (_, true) => match version {
            // Los nodos Knots reportan la versión de Core en el segmento
            // Satoshi, así que se exige ese formato.
            Some(v) => Some((format!("%/Satoshi:{}%/Knots:%", v), None)),
            None => Some(("%Knots:%".to_string(), None)),
        },
        (true, false) => {
            // Core: se excluyen los user agent de Knots, que también llevan
            // el segmento Satoshi.
            let include = match version {
                Some(v) => format!("%/Satoshi:{}%", v),
                None => "%/Satoshi:%".to_string(),
            };
            Some((include, Some("%Knots%".to_string())))
        }
        _ => None,
    }
}

/// Porcentaje de `part` sobre `total`, redondeado a un decimal. Devuelve 0.0
/// si `total` es cero para evitar una división por cero.
fn share_pct(part: i64, total: i64) -> f64 {
    if total <= 0 {
        return 0.0;
    }
    ((part as f64 / total as f64) * 100.0 * 10.0).round() / 10.0
}

/// Agrega en Rust los conteos `soft` de los nodos entrantes (resultado de
/// `SELECT soft, COUNT(*) FROM bnetwork WHERE incoming GROUP BY soft`) en el
/// payload de /api/v2/software. Función pura: no consulta la base de datos ni
/// el reloj; quien llama añade `updated_at`.
pub fn aggregate_software_stats(rows: &[(Option<String>, i64)]) -> serde_json::Value {
    let reachable: i64 = rows.iter().map(|(_, count)| *count).sum();

    let mut clients: BTreeMap<String, i64> = BTreeMap::new();
    let mut versions: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut core_nodes: i64 = 0;
    let mut core_majors: BTreeMap<u32, i64> = BTreeMap::new();

    for (soft, count) in rows {
        let parsed = parse_user_agent(soft.as_deref().unwrap_or(""));
        *clients.entry(parsed.client.clone()).or_insert(0) += count;
        *versions
            .entry((parsed.client.clone(), parsed.version.clone()))
            .or_insert(0) += count;
        if parsed.client == "Bitcoin Core" {
            core_nodes += count;
            if let Some(major) = parsed.major {
                *core_majors.entry(major).or_insert(0) += count;
            }
        }
    }

    let mut client_list: Vec<(String, i64)> = clients.into_iter().collect();
    client_list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let clients_json: Vec<serde_json::Value> = client_list
        .into_iter()
        .map(|(client, nodes)| {
            json!({
                "client": client,
                "nodes": nodes,
                "share": share_pct(nodes, reachable)
            })
        })
        .collect();

    let mut version_list: Vec<((String, String), i64)> = versions.into_iter().collect();
    version_list.sort_by(|a, b| {
        b.1
            .cmp(&a.1)
            .then_with(|| (&a.0 .0, &a.0 .1).cmp(&(&b.0 .0, &b.0 .1)))
    });
    let versions_json: Vec<serde_json::Value> = version_list
        .into_iter()
        .take(25)
        .map(|((client, version), nodes)| {
            json!({
                "client": client,
                "version": version,
                "nodes": nodes,
                "share": share_pct(nodes, reachable)
            })
        })
        .collect();

    // Bitcoin Core mantiene aproximadamente las 3 últimas versiones
    // mayores; una major por debajo de latest-2 ya no recibe parches de
    // seguridad. Solo se considera "última" una major con >= 100 nodos.
    let core_latest_major: Option<u32> = core_majors
        .iter()
        .filter(|(_, count)| **count >= 100)
        .map(|(&major, _)| major)
        .max();

    let core_eol_nodes: i64 = match core_latest_major {
        Some(latest) => core_majors
            .iter()
            .filter(|(major, _)| (**major as i64) < (latest as i64) - 2)
            .map(|(_, count)| *count)
            .sum(),
        None => 0,
    };

    let mut major_list: Vec<(u32, i64)> = core_majors.into_iter().collect();
    major_list.sort_by(|a, b| b.0.cmp(&a.0));
    let core_majors_json: Vec<serde_json::Value> = major_list
        .into_iter()
        .take(10)
        .map(|(major, nodes)| {
            json!({
                "major": major,
                "nodes": nodes,
                "share": share_pct(nodes, core_nodes)
            })
        })
        .collect();

    json!({
        "reachable": reachable,
        "clients": clients_json,
        "versions": versions_json,
        "core_latest_major": core_latest_major,
        "core_majors": core_majors_json,
        "core_eol_nodes": core_eol_nodes,
        "core_eol_share": share_pct(core_eol_nodes, reachable)
    })
}

#[cfg(test)]
mod software_tests {
    use super::{aggregate_software_stats, parse_user_agent, soft_search_patterns};
    use serde_json::json;

    fn parsed(ua: &str) -> (String, String, Option<u32>) {
        let agent = parse_user_agent(ua);
        (agent.client, agent.version, agent.major)
    }

    #[test]
    fn parses_bitcoin_core() {
        assert_eq!(
            parsed("/Satoshi:30.0.0/"),
            ("Bitcoin Core".to_string(), "30.0.0".to_string(), Some(30))
        );
        // El comentario entre paréntesis se elimina de la versión.
        assert_eq!(
            parsed("/Satoshi:29.1.0(comment)/"),
            ("Bitcoin Core".to_string(), "29.1.0".to_string(), Some(29))
        );
    }

    #[test]
    fn core_zero_major_uses_second_number() {
        assert_eq!(
            parsed("/Satoshi:0.21.1/"),
            ("Bitcoin Core".to_string(), "0.21.1".to_string(), Some(21))
        );
    }

    #[test]
    fn parses_bitcoin_knots() {
        // Knots toma la versión de Satoshi cuando está presente.
        assert_eq!(
            parsed("/Satoshi:28.1.0/Knots:20250305/"),
            ("Bitcoin Knots".to_string(), "28.1.0".to_string(), Some(28))
        );
        assert_eq!(
            parsed("/Satoshi:27.0.0/Knots:20240801/"),
            ("Bitcoin Knots".to_string(), "27.0.0".to_string(), Some(27))
        );
        // Sin Satoshi, usa su propia versión.
        assert_eq!(
            parsed("/Knots:20250305/"),
            ("Bitcoin Knots".to_string(), "20250305".to_string(), Some(20250305))
        );
    }

    #[test]
    fn parses_other_clients() {
        assert_eq!(
            parsed("/btcd:0.24.2/"),
            ("btcd".to_string(), "0.24.2".to_string(), Some(0))
        );
        assert_eq!(
            parsed("/bcoin:2.2.0/"),
            ("bcoin".to_string(), "2.2.0".to_string(), Some(2))
        );
        assert_eq!(
            parsed("/Gocoin:1.11.0/"),
            ("Gocoin".to_string(), "1.11.0".to_string(), Some(1))
        );
        assert_eq!(
            parsed("/libbitcoin:3.8.0/"),
            ("libbitcoin".to_string(), "3.8.0".to_string(), Some(3))
        );
        assert_eq!(
            parsed("/Floresta:0.8.0/"),
            ("Floresta".to_string(), "0.8.0".to_string(), Some(0))
        );
        assert_eq!(
            parsed("/Bitcoin ABC:0.21.9/"),
            ("Bitcoin ABC".to_string(), "0.21.9".to_string(), Some(0))
        );
    }

    #[test]
    fn unparsable_agents_are_unknown() {
        assert_eq!(
            parsed(""),
            ("Unknown".to_string(), String::new(), None)
        );
        assert_eq!(
            parsed("no-es-un-user-agent"),
            ("Unknown".to_string(), String::new(), None)
        );
        // Segmento reconocido pero sin versión.
        assert_eq!(
            parsed("/Satoshi:/"),
            ("Bitcoin Core".to_string(), String::new(), None)
        );
    }

    #[test]
    fn aggregation_of_empty_input_is_zeroed() {
        let payload = aggregate_software_stats(&[]);
        assert_eq!(payload["reachable"], json!(0));
        assert_eq!(payload["clients"], json!([]));
        assert_eq!(payload["versions"], json!([]));
        assert!(payload["core_latest_major"].is_null());
        assert_eq!(payload["core_majors"], json!([]));
        assert_eq!(payload["core_eol_nodes"], json!(0));
        assert_eq!(payload["core_eol_share"], json!(0.0));
    }

    #[test]
    fn aggregation_groups_clients_and_versions() {
        let rows = vec![
            (Some("/Satoshi:30.0.0/".to_string()), 150_i64),
            (Some("/Satoshi:29.1.0/".to_string()), 120),
            (Some("/Satoshi:0.21.1/".to_string()), 30),
            (Some("/btcd:0.24.2/".to_string()), 10),
        ];
        let payload = aggregate_software_stats(&rows);

        assert_eq!(payload["reachable"], json!(310));

        // clients ordenado de forma descendente por nº de nodos.
        assert_eq!(
            payload["clients"][0],
            json!({"client": "Bitcoin Core", "nodes": 300, "share": 96.8})
        );
        assert_eq!(
            payload["clients"][1],
            json!({"client": "btcd", "nodes": 10, "share": 3.2})
        );

        // versions también descendente, con share sobre el total.
        assert_eq!(
            payload["versions"][0],
            json!({"client": "Bitcoin Core", "version": "30.0.0", "nodes": 150, "share": 48.4})
        );
        assert_eq!(
            payload["versions"][1],
            json!({"client": "Bitcoin Core", "version": "29.1.0", "nodes": 120, "share": 38.7})
        );
        assert_eq!(payload["versions"].as_array().unwrap().len(), 4);

        // Majors de Core: 30 (150), 29 (120), 21 (30), descendentes.
        assert_eq!(payload["core_latest_major"], json!(30));
        assert_eq!(
            payload["core_majors"][0],
            json!({"major": 30, "nodes": 150, "share": 50.0})
        );
        assert_eq!(
            payload["core_majors"][1],
            json!({"major": 29, "nodes": 120, "share": 40.0})
        );
        assert_eq!(
            payload["core_majors"][2],
            json!({"major": 21, "nodes": 30, "share": 10.0})
        );

        // EOL: majors < 30 - 2 = 28 -> solo el 21.
        assert_eq!(payload["core_eol_nodes"], json!(30));
        assert_eq!(payload["core_eol_share"], json!(9.7));
    }

    #[test]
    fn core_latest_major_requires_at_least_100_nodes() {
        let rows = vec![
            (Some("/Satoshi:31.0.0/".to_string()), 50_i64),
            (Some("/Satoshi:30.0.0/".to_string()), 120),
        ];
        let payload = aggregate_software_stats(&rows);
        // El 31 no llega a 100 nodos, así que la última major válida es 30.
        assert_eq!(payload["core_latest_major"], json!(30));
        // EOL: majors < 28 -> ninguno de los dos.
        assert_eq!(payload["core_eol_nodes"], json!(0));
        assert_eq!(payload["core_eol_share"], json!(0.0));
    }

    #[test]
    fn versions_list_is_capped_at_25() {
        let rows: Vec<(Option<String>, i64)> = (0..30)
            .map(|i| (Some(format!("/Satoshi:{}.0.0/", i)), 1_i64))
            .collect();
        let payload = aggregate_software_stats(&rows);
        assert_eq!(payload["versions"].as_array().unwrap().len(), 25);
    }

    #[test]
    fn soft_search_recognizes_bitcoin_core() {
        let (include, exclude) = soft_search_patterns("Bitcoin Core").unwrap();
        assert_eq!(include, "%/Satoshi:%");
        assert_eq!(exclude, Some("%Knots%".to_string()));
    }

    #[test]
    fn soft_search_accepts_version_prefix_for_core() {
        let (include, exclude) = soft_search_patterns("bitcoin core 31").unwrap();
        assert_eq!(include, "%/Satoshi:31%");
        assert_eq!(exclude, Some("%Knots%".to_string()));
    }

    #[test]
    fn soft_search_accepts_dotted_version_for_core() {
        let (include, _) = soft_search_patterns("Core 31.1").unwrap();
        assert_eq!(include, "%/Satoshi:31.1%");
    }

    #[test]
    fn soft_search_recognizes_knots_without_version() {
        let (include, exclude) = soft_search_patterns("Knots").unwrap();
        assert_eq!(include, "%Knots:%");
        assert_eq!(exclude, None);
    }

    #[test]
    fn soft_search_recognizes_bitcoin_knots_with_version() {
        let (include, exclude) = soft_search_patterns("Bitcoin Knots 29").unwrap();
        assert_eq!(include, "%/Satoshi:29%/Knots:%");
        assert_eq!(exclude, None);
    }

    #[test]
    fn soft_search_rejects_injection_attempt() {
        // El ";" no es válido en una versión, así que la consulta no nombra
        // un cliente conocido y no se generan patrones.
        assert!(soft_search_patterns("core 31;drop").is_none());
    }

    #[test]
    fn soft_search_rejects_pure_address() {
        // "1.2.3.4" no es un nombre de cliente.
        assert!(soft_search_patterns("1.2.3.4").is_none());
    }

    #[test]
    fn soft_search_rejects_empty_query() {
        assert!(soft_search_patterns("").is_none());
    }
}

/// ASNs conocidos de proveedores de hosting/nube. Se usa para calcular qué
/// parte de los nodos geolocalizados está alojada en infraestructura
/// centralizada (frente a nodos residenciales).
pub const HOSTING_ASNS: &[&str] = &[
    "24940", "213230", "16276", "16509", "14618", "396982", "15169", "14061", "8075", "63949",
    "51167", "20473", "31898", "45102", "132203", "12876", "197540", "47583", "8560", "60781",
    "16265", "40021", "202425", "9009", "36352", "53667", "136907", "7224", "62567", "54825",
    "19318", "211252", "210558", "29802", "46606", "26496",
];

/// `true` si el ASN (texto decimal, p. ej. "16509") pertenece a un proveedor
/// de hosting/nube conocido.
pub fn is_hosting_asn(asn: &str) -> bool {
    HOSTING_ASNS.contains(&asn)
}

/// Coeficiente de Nakamoto sobre una distribución de conteos: el mínimo
/// número de grupos cuya suma supera estrictamente el 50% de `total`. La
/// comparación se hace con enteros (2 * suma > total) para evitar errores de
/// coma flotante. Devuelve `None` si no hay conteos o ninguno alcanza la
/// mayoría estricta.
pub fn nakamoto_index(counts: &[i64], total: i64) -> Option<i64> {
    if total <= 0 {
        return None;
    }
    let mut sorted: Vec<i64> = counts.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut cumulative: i64 = 0;
    for (index, count) in sorted.iter().enumerate() {
        cumulative += count;
        if 2 * cumulative > total {
            return Some(index as i64 + 1);
        }
    }
    None
}

/// Índice de Herfindahl-Hirschman de la distribución `counts` sobre `total`:
/// suma de los cuadrados de las cuotas (0-1), redondeado a 3 decimales.
/// Devuelve 0.0 si no hay base sobre la que dividir.
pub fn hhi_index(counts: &[i64], total: i64) -> f64 {
    if total <= 0 {
        return 0.0;
    }
    let total = total as f64;
    let sum: f64 = counts
        .iter()
        .map(|count| {
            let share = *count as f64 / total;
            share * share
        })
        .sum();
    (sum * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod decentralization_tests {
    use super::{hhi_index, is_hosting_asn, nakamoto_index, HOSTING_ASNS};

    #[test]
    fn hosting_asn_known_providers() {
        assert!(is_hosting_asn("16509")); // AWS
        assert!(is_hosting_asn("24940")); // Hetzner
        assert!(is_hosting_asn("26496")); // GoDaddy
        assert!(is_hosting_asn("396982")); // Google Cloud
        assert!(!is_hosting_asn("3237")); // ASN residencial de ejemplo
        assert!(!is_hosting_asn("0")); // fallo de búsqueda de ASN
        assert!(!is_hosting_asn(""));
        assert!(!is_hosting_asn("AS16509"));
    }

    #[test]
    fn hosting_asn_list_is_complete() {
        // 36 ASNs listados en la especificación de la tarea.
        assert_eq!(HOSTING_ASNS.len(), 36);
        let mut sorted: Vec<&str> = HOSTING_ASNS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), HOSTING_ASNS.len());
    }

    #[test]
    fn nakamoto_needs_strict_majority() {
        // El primer grupo ya supera el 50%.
        assert_eq!(nakamoto_index(&[6, 3, 1], 10), Some(1));
        // Exactamente el 50% no basta: hacen falta dos grupos (60%).
        assert_eq!(nakamoto_index(&[5, 5], 10), Some(2));
        assert_eq!(nakamoto_index(&[5, 4, 1], 10), Some(2));
        // El orden de entrada no importa.
        assert_eq!(nakamoto_index(&[1, 6, 3], 10), Some(1));
        // Cinco grupos iguales de 20: 3 grupos suman 60 > 50.
        assert_eq!(nakamoto_index(&[20; 5], 100), Some(3));
        // Sin mayoría posible o sin datos.
        assert_eq!(nakamoto_index(&[5], 10), None); // 50% exacto no supera
        // La suma de los conteos no llega al 50% del total.
        assert_eq!(nakamoto_index(&[4, 3, 2, 1], 21), None);
        assert_eq!(nakamoto_index(&[], 10), None);
        assert_eq!(nakamoto_index(&[1], 0), None);
        assert_eq!(nakamoto_index(&[], 0), None);
    }

    #[test]
    fn hhi_is_sum_of_squared_shares() {
        // Concentración total: un único grupo con el 100%.
        assert_eq!(hhi_index(&[100], 100), 1.0);
        // Dos grupos iguales: 2 * 0.5^2 = 0.5.
        assert_eq!(hhi_index(&[50, 50], 100), 0.5);
        // Diez grupos iguales: 10 * 0.1^2 = 0.1.
        assert_eq!(hhi_index(&[10; 10], 100), 0.1);
        // Redondeo a 3 decimales: 3 grupos de un tercio -> 0.333.
        assert_eq!(hhi_index(&[1, 1, 1], 3), 0.333);
        // Sin datos o sin base.
        assert_eq!(hhi_index(&[], 10), 0.0);
        assert_eq!(hhi_index(&[5], 0), 0.0);
    }
}

/// Métricas simples válidas para /api/v2/history: claves de primer nivel de
/// un snapshot de red.
const HISTORY_SIMPLE_METRICS: &[&str] = &[
    "reachable",
    "total_known",
    "archive",
    "pruned",
    "synced",
    "tip_height",
];

/// Redes válidas para las métricas `network:<red>`.
const HISTORY_NETWORKS: &[&str] = &["ipv4", "ipv6", "onion", "i2p", "cjdns", "yggdrasil"];

/// Servicios válidos para las métricas `service:<servicio>`.
const HISTORY_SERVICES: &[&str] = &[
    "p2p_v2",
    "compact_filters",
    "witness",
    "bloom",
    "network_limited",
];

/// `true` si `metric` es una métrica válida para /api/v2/history. Los
/// prefijos `client:`, `country:` y `asn:` aceptan cualquier clave dinámica
/// no vacía (nombre de cliente, código ISO de país, ASN).
pub fn is_valid_history_metric(metric: &str) -> bool {
    if HISTORY_SIMPLE_METRICS.contains(&metric) {
        return true;
    }
    if let Some(network) = metric.strip_prefix("network:") {
        return HISTORY_NETWORKS.contains(&network);
    }
    if let Some(service) = metric.strip_prefix("service:") {
        return HISTORY_SERVICES.contains(&service);
    }
    metric
        .strip_prefix("client:")
        .or_else(|| metric.strip_prefix("country:"))
        .or_else(|| metric.strip_prefix("asn:"))
        .map(|rest| !rest.is_empty())
        .unwrap_or(false)
}

/// Extrae el valor de `metric` de los datos de un snapshot de red. Función
/// pura: no consulta la base de datos. Devuelve `None` cuando la clave no
/// existe en el snapshot (p. ej. filas backfilleadas), para que quien llama
/// pueda reportar `null` en vez de inventar un valor.
pub fn metric_value(data: &serde_json::Value, metric: &str) -> Option<f64> {
    let value = if let Some(network) = metric.strip_prefix("network:") {
        data.get("networks")?.get(network)
    } else if let Some(client) = metric.strip_prefix("client:") {
        data.get("clients")?.get(client)
    } else if let Some(country) = metric.strip_prefix("country:") {
        data.get("countries")?.get(country)
    } else if let Some(asn) = metric.strip_prefix("asn:") {
        data.get("asns")?.get(asn)
    } else if let Some(service) = metric.strip_prefix("service:") {
        data.get("services")?.get(service)
    } else {
        data.get(metric)
    };
    value.and_then(serde_json::Value::as_f64)
}

/// ¿Afecta un hueco de datos de la red `gap_network` ('onion', 'i2p' o
/// 'clearnet') a la serie `metric`? Las series de otra red concreta no se
/// ven afectadas; países y ASN solo existen para clearnet; el resto
/// (alcanzables, clientes, servicios, cuotas...) sí.
pub fn metric_affected_by_gap(metric: &str, gap_network: &str) -> bool {
    if let Some(network) = metric.strip_prefix("network:") {
        return match gap_network {
            "clearnet" => network == "ipv4" || network == "ipv6",
            other => network == other,
        };
    }
    if metric.starts_with("country:") || metric.starts_with("asn:") {
        return gap_network == "clearnet";
    }
    true
}

/// Selecciona a lo sumo `max` índices de una serie de `len` elementos de
/// forma uniforme, conservando siempre el primero y el último. Función pura,
/// usada para submuestrear series temporales.
pub fn downsample_indices(len: usize, max: usize) -> Vec<usize> {
    if max == 0 || len == 0 {
        return vec![];
    }
    if len <= max {
        return (0..len).collect();
    }
    if max == 1 {
        return vec![len - 1];
    }
    (0..max)
        .map(|i| (i * (len - 1)) / (max - 1))
        .collect()
}

#[cfg(test)]
mod history_tests {
    use super::{downsample_indices, is_valid_history_metric, metric_affected_by_gap, metric_value};
    use serde_json::json;

    fn snapshot() -> serde_json::Value {
        json!({
            "reachable": 100,
            "total_known": 10000,
            "networks": {
                "ipv4": 90, "ipv6": 5, "onion": 3,
                "i2p": 1, "cjdns": 0, "yggdrasil": 1
            },
            "archive": 40,
            "pruned": 10,
            "clients": { "Bitcoin Core": 80, "Bitcoin Knots": 15, "other": 5 },
            "countries": { "ES": 30, "US": 20 },
            "asns": { "16509": 12 },
            "services": {
                "witness": 50, "compact_filters": 5, "bloom": 3,
                "p2p_v2": 60, "network_limited": 8
            },
            "tip_height": 900000,
            "synced": 95
        })
    }

    #[test]
    fn gap_affects_only_related_metrics() {
        assert!(metric_affected_by_gap("reachable", "onion"));
        assert!(metric_affected_by_gap("network:onion", "onion"));
        assert!(!metric_affected_by_gap("network:ipv4", "onion"));
        assert!(metric_affected_by_gap("network:ipv6", "clearnet"));
        assert!(!metric_affected_by_gap("country:ES", "onion"));
        assert!(metric_affected_by_gap("country:ES", "clearnet"));
        assert!(metric_affected_by_gap("client:Bitcoin Knots", "i2p"));
    }

    #[test]
    fn metric_value_reads_simple_and_prefixed_metrics() {
        let data = snapshot();
        assert_eq!(metric_value(&data, "reachable"), Some(100.0));
        assert_eq!(metric_value(&data, "total_known"), Some(10000.0));
        assert_eq!(metric_value(&data, "archive"), Some(40.0));
        assert_eq!(metric_value(&data, "pruned"), Some(10.0));
        assert_eq!(metric_value(&data, "synced"), Some(95.0));
        assert_eq!(metric_value(&data, "tip_height"), Some(900000.0));
        assert_eq!(metric_value(&data, "network:ipv4"), Some(90.0));
        assert_eq!(metric_value(&data, "network:yggdrasil"), Some(1.0));
        assert_eq!(metric_value(&data, "client:Bitcoin Knots"), Some(15.0));
        assert_eq!(metric_value(&data, "client:other"), Some(5.0));
        assert_eq!(metric_value(&data, "country:ES"), Some(30.0));
        assert_eq!(metric_value(&data, "asn:16509"), Some(12.0));
        assert_eq!(metric_value(&data, "service:p2p_v2"), Some(60.0));
        assert_eq!(metric_value(&data, "service:network_limited"), Some(8.0));
    }

    #[test]
    fn metric_value_returns_none_for_missing_keys() {
        let data = snapshot();
        // Las filas backfilleadas solo tienen los conteos básicos.
        let backfilled = json!({
            "reachable": 5,
            "total_known": 100,
            "networks": { "ipv4": 4, "ipv6": 1, "onion": 0 },
            "archive": 2,
            "backfilled": true
        });
        assert_eq!(metric_value(&backfilled, "reachable"), Some(5.0));
        assert_eq!(metric_value(&backfilled, "total_known"), Some(100.0));
        assert_eq!(metric_value(&backfilled, "pruned"), None);
        assert_eq!(metric_value(&backfilled, "network:i2p"), None);
        assert_eq!(metric_value(&backfilled, "client:Bitcoin Knots"), None);
        assert_eq!(metric_value(&backfilled, "country:ES"), None);
        assert_eq!(metric_value(&backfilled, "asn:16509"), None);
        assert_eq!(metric_value(&backfilled, "service:witness"), None);
        assert_eq!(metric_value(&backfilled, "tip_height"), None);
        // Snapshot vacío y valores no numéricos.
        assert_eq!(metric_value(&json!({}), "reachable"), None);
        assert_eq!(metric_value(&data, "networks"), None);
    }

    #[test]
    fn valid_history_metrics() {
        for metric in &[
            "reachable",
            "total_known",
            "archive",
            "pruned",
            "synced",
            "tip_height",
            "network:ipv4",
            "network:ipv6",
            "network:onion",
            "network:i2p",
            "network:cjdns",
            "network:yggdrasil",
            "service:p2p_v2",
            "service:compact_filters",
            "service:witness",
            "service:bloom",
            "service:network_limited",
            "client:Bitcoin Knots",
            "client:Bitcoin Core",
            "country:ES",
            "asn:16509",
        ] {
            assert!(is_valid_history_metric(metric), "{}", metric);
        }
        for metric in &[
            "",
            "unknown",
            "reachable ",
            "network:",
            "network:bogus",
            "service:",
            "service:unknown",
            "client:",
            "country:",
            "asn:",
            "network",
            "version:30.0.0",
        ] {
            assert!(!is_valid_history_metric(metric), "{}", metric);
        }
    }

    #[test]
    fn downsample_keeps_all_when_under_the_cap() {
        assert_eq!(downsample_indices(0, 200), Vec::<usize>::new());
        assert_eq!(downsample_indices(5, 200), vec![0, 1, 2, 3, 4]);
        assert_eq!(
            downsample_indices(200, 200),
            (0..200).collect::<Vec<usize>>()
        );
    }

    #[test]
    fn downsample_is_evenly_spaced_and_keeps_last() {
        let indices = downsample_indices(1000, 200);
        assert_eq!(indices.len(), 200);
        assert_eq!(indices.first(), Some(&0));
        assert_eq!(indices.last(), Some(&999));
        for pair in indices.windows(2) {
            assert!(pair[1] > pair[0]);
        }
    }

    #[test]
    fn downsample_edge_cases() {
        assert_eq!(downsample_indices(10, 1), vec![9]);
        assert_eq!(downsample_indices(10, 0), Vec::<usize>::new());
        assert_eq!(downsample_indices(3, 2), vec![0, 2]);
    }
}
