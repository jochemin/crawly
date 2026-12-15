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
