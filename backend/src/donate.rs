// Derivación de direcciones de donación Bitcoin a partir de la clave
// pública extendida de la cuenta (xpub/zpub) y obtención de la dirección
// actual desde la base de datos. La derivación y las comprobaciones son
// funciones puras (cubiertas por los tests); no hay acceso a la red.

use anyhow::{anyhow, bail, Context};
use bitcoin::bip32::{ChildNumber, Xpub};
use bitcoin::secp256k1::Secp256k1;
use bitcoin::{Address, KnownHrp};

use crate::db::Database;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

// Bytes de versión de una xpub (pública extendida, mainnet)
const XPUB_VERSION: [u8; 4] = [0x04, 0x88, 0xB2, 0x1E];
// Bytes de versión de una zpub (pública extendida BIP84, mainnet)
const ZPUB_VERSION: [u8; 4] = [0x04, 0xB2, 0x47, 0x46];

// Longitud de una clave pública extendida codificada (4 de versión + 74 de datos)
const XPUB_LEN: usize = 78;

/// Analiza una clave pública extendida de cuenta ("xpub..." o "zpub...",
/// BIP84), ignorando espacios alrededor. La crate bitcoin solo sabe
/// analizar xpub, así que una zpub se convierte sustituyendo sus 4 bytes
/// de versión por los de xpub antes de decodificarla.
///
/// Nunca se aceptan claves privadas: "xprv", "zprv", "yprv" o "tprv"
/// producen un error.
pub fn parse_account_xpub(s: &str) -> anyhow::Result<Xpub> {
    let s = s.trim();

    // Las claves privadas nunca son aceptadas, ni siquiera por error.
    let lower = s.to_ascii_lowercase();
    for prefix in ["xprv", "zprv", "yprv", "tprv"] {
        if lower.starts_with(prefix) {
            bail!("Las claves privadas nunca son aceptadas (empieza por '{}')", prefix);
        }
    }

    // Decodificación base58check: 4 bytes de versión + 74 bytes de datos.
    let mut decoded = bitcoin::base58::decode_check(s)
        .map_err(|e| anyhow!("Cadena base58check no válida: {}", e))?;

    if decoded.len() != XPUB_LEN {
        bail!("Longitud no válida para una clave extendida: {}", decoded.len());
    }

    if decoded.starts_with(&XPUB_VERSION) {
        // xpub: se decodifica tal cual.
        Xpub::decode(&decoded).map_err(|e| anyhow!("xpub no válida: {}", e))
    } else if decoded.starts_with(&ZPUB_VERSION) {
        // zpub: se sustituyen los bytes de versión y se decodifica como xpub.
        decoded[..4].copy_from_slice(&XPUB_VERSION);
        Xpub::decode(&decoded).map_err(|e| anyhow!("zpub no válida: {}", e))
    } else {
        bail!("Versión de clave extendida no soportada (se esperaba xpub... o zpub...)");
    }
}

/// Deriva la dirección de donación (SegWit nativo P2WPKH, mainnet) para
/// el índice indicado de la cadena externa de la cuenta: ruta BIP44
/// 0/index relativa a la clave de cuenta, sin endurecer.
pub fn donation_address(xpub: &Xpub, index: u32) -> anyhow::Result<Address> {
    let secp = Secp256k1::new();
    let derived = xpub.derive_pub(
        &secp,
        &[
            ChildNumber::Normal { index: 0 },
            ChildNumber::Normal { index },
        ],
    )?;
    let pk = derived.to_pub();
    Ok(Address::p2wpkh(&pk, KnownHrp::Mainnet))
}

/// Comprobación de seguridad: la dirección guardada en la base de datos
/// para el índice `idx` debe coincidir con la derivada de `xpub`. Si no,
/// la clave configurada es incorrecta y la dirección no se sirve.
fn check_stored_address(xpub: &Xpub, idx: i32, address: &str) -> anyhow::Result<String> {
    let expected = donation_address(xpub, idx as u32)?.to_string();
    if expected != address {
        bail!(
            "La dirección guardada en el índice {} no corresponde a la clave configurada",
            idx
        );
    }
    Ok(address.to_string())
}

/// Devuelve la dirección de donación actual: la de menor índice que aún
/// no se ha usado. Si no hay ninguna, deriva la del siguiente índice (el
/// mayor guardado más uno, o cero si la tabla está vacía), la guarda y la
/// devuelve.
///
/// Si la dirección guardada no coincide con la derivación de su índice,
/// la clave configurada es incorrecta y se devuelve un error en vez de
/// servir esa dirección.
pub async fn ensure_current(db: &Database, xpub: &Xpub) -> anyhow::Result<String> {
    if let Some((idx, address)) = db.current_donation_address().await? {
        return check_stored_address(xpub, idx, &address);
    }

    // No hay ninguna dirección sin usar: se deriva la del siguiente índice.
    let next_idx: i32 =
        sqlx::query_scalar("SELECT COALESCE(MAX(idx) + 1, 0) FROM donation_addresses")
            .fetch_one(&db.0)
            .await
            .context("Fallo al leer el último índice de donación")?;

    let address = donation_address(xpub, next_idx as u32)?.to_string();
    db.insert_donation_address(next_idx, &address).await?;
    Ok(address)
}

/// Comprobación pura de la respuesta de la API de direcciones de
/// mempool.space: `Some(true)` si la dirección tiene transacciones
/// (confirmadas o de mempool), `Some(false)` si ninguna, y `None` si
/// faltan los campos esperados o no son numéricos.
pub fn has_transactions(json: &serde_json::Value) -> Option<bool> {
    let chain = json.get("chain_stats")?.get("tx_count")?.as_u64()?;
    let mempool = json.get("mempool_stats")?.get("tx_count")?.as_u64()?;
    Some(chain + mempool > 0)
}

// ---------------------------------------------------------------------
// Clave de la cuenta (leída una vez al arrancar) y API pública.
// ---------------------------------------------------------------------

static ACCOUNT: std::sync::OnceLock<Option<Xpub>> = std::sync::OnceLock::new();

/// Lee CRAWLY_DONATE_XPUB una sola vez. Si falta o no es válida, las
/// donaciones quedan desactivadas (aviso único; la clave nunca se registra).
pub fn init_from_env() -> Option<Xpub> {
    ACCOUNT
        .get_or_init(|| match std::env::var("CRAWLY_DONATE_XPUB") {
            Err(_) => {
                tracing::warn!("[Donaciones] Desactivadas: CRAWLY_DONATE_XPUB no está definida");
                None
            }
            Ok(s) => match parse_account_xpub(&s) {
                Ok(x) => {
                    tracing::info!("[Donaciones] Activadas");
                    Some(x)
                }
                Err(_) => {
                    // No se incluye el error: podría contener parte de la clave.
                    tracing::warn!("[Donaciones] Desactivadas: CRAWLY_DONATE_XPUB no es una xpub/zpub válida");
                    None
                }
            },
        })
        .clone()
}

fn account() -> Option<&'static Xpub> {
    ACCOUNT.get().and_then(|o| o.as_ref())
}

/// URI BIP21 de una dirección.
pub fn bip21_uri(address: &str) -> String {
    format!("bitcoin:{}", address)
}

/// URI en mayúsculas para el QR (modo alfanumérico: QR más pequeño).
pub fn qr_payload(address: &str) -> String {
    bip21_uri(address).to_uppercase()
}

/// SVG del QR (corrección M, zona de silencio, ~300 px).
pub fn qr_svg(data: &str) -> anyhow::Result<String> {
    use qrcode::render::svg;
    use qrcode::{EcLevel, QrCode};
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M)
        .map_err(|e| anyhow!("No se pudo generar el QR: {:?}", e))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(300, 300)
        .quiet_zone(true)
        .dark_color(svg::Color("#13202E"))
        .light_color(svg::Color("#FFFFFF"))
        .build())
}


fn no_configurado() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(header::CACHE_CONTROL, "no-store")],
        axum::Json(serde_json::json!({"error": "donations not configured"})),
    )
        .into_response()
}

fn error_interno() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CACHE_CONTROL, "no-store")],
        axum::Json(serde_json::json!({"error": "donation address unavailable"})),
    )
        .into_response()
}

/// GET /api/v2/donate
pub async fn donate_api(
    axum::Extension(db): axum::Extension<std::sync::Arc<Database>>,
) -> Response {
    let Some(xpub) = account() else {
        return no_configurado();
    };
    match ensure_current(&db, xpub).await {
        Ok(address) => (
            [(header::CACHE_CONTROL, "no-store")],
            axum::Json(serde_json::json!({
                "address": address,
                "uri": bip21_uri(&address),
                "qr": "/api/v2/donate/qr.svg",
            })),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("[Donaciones] No se pudo obtener la dirección actual: {:?}", e);
            error_interno()
        }
    }
}

/// GET /api/v2/donate/qr.svg
pub async fn donate_qr_api(
    axum::Extension(db): axum::Extension<std::sync::Arc<Database>>,
) -> Response {
    let Some(xpub) = account() else {
        return no_configurado();
    };
    let svg = match ensure_current(&db, xpub).await {
        Ok(address) => qr_svg(&qr_payload(&address)),
        Err(e) => Err(e),
    };
    match svg {
        Ok(svg) => (
            [
                (header::CONTENT_TYPE, "image/svg+xml"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            svg,
        )
            .into_response(),
        Err(e) => {
            tracing::error!("[Donaciones] No se pudo generar el QR: {:?}", e);
            error_interno()
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    // Vector de prueba oficial de BIP84 (cuenta de solo visualización).
    const ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";

    #[test]
    fn zpub_deriva_direcciones_bip84() {
        let xpub = parse_account_xpub(ZPUB).expect("zpub válida");

        let addr0 = donation_address(&xpub, 0).expect("índice 0");
        assert_eq!(addr0.to_string(), "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu");

        let addr1 = donation_address(&xpub, 1).expect("índice 1");
        assert_eq!(addr1.to_string(), "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g");
    }

    #[test]
    fn xpub_se_acepta() {
        // Convierte la zpub a xpub (misma cuenta): se sustituyen los bytes
        // de versión y se re-codifica; debe derivar la misma dirección.
        let mut bytes = bitcoin::base58::decode_check(ZPUB).expect("zpub válida");
        bytes[..4].copy_from_slice(&XPUB_VERSION);
        let xpub_str = bitcoin::base58::encode_check(&bytes);
        let xpub = parse_account_xpub(&xpub_str).expect("xpub válida");
        let addr = donation_address(&xpub, 0).expect("índice 0");
        assert_eq!(addr.to_string(), "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu");
    }

    #[test]
    fn rechaza_claves_privadas() {
        // Ninguna variante de clave privada puede colarse.
        for s in [
            "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LuF0uRgk",
            "zprvAdg6i94rCG4ELjwhaA67Zi3kd8JQC4WsM4nm4hJhwPVQ2tD9yTb9DkqV3u2qK9",
            "yprvAHMrPVYpSp99kqyu4H2hDsaZf1gi8GM5v2R2mcBvxZzvLTXwGFxXgx17MVLc9v3y",
            "tprv8ZgxMBicQKsPd3aTK38s1aTJGTEjro1MLHgGvfJhhyDDKBRxf2uF9E5gB9zJ7y",
        ] {
            let err = parse_account_xpub(s).unwrap_err();
            let msg = format!("{}", err);
            assert!(
                msg.contains("privadas"),
                "debe mencionar claves privadas: {}",
                msg
            );
        }
    }

    #[test]
    fn rechaza_basura() {
        for s in [
            "",
            "no es una clave",
            "xpub1234",
            "0123456789abcdef",
            &"z".repeat(111),
        ] {
            assert!(parse_account_xpub(s).is_err(), "debería rechazar: '{}'", s);
        }
    }

    #[test]
    fn ignora_espacios_alrededor() {
        let xpub = parse_account_xpub(&format!("  {}  ", ZPUB)).expect("con espacios");
        let addr = donation_address(&xpub, 0).expect("índice 0");
        assert_eq!(addr.to_string(), "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu");
    }

    #[test]
    fn check_stored_acepta_la_direccion_derivada() {
        // La dirección guardada coincide con la derivación: se sirve.
        let xpub = parse_account_xpub(ZPUB).expect("zpub válida");
        let addr =
            check_stored_address(&xpub, 0, "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu")
                .expect("índice 0");
        assert_eq!(addr, "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu");
    }

    #[test]
    fn check_stored_rechaza_una_direccion_ajena() {
        // La dirección guardada es la del índice 1, pero se pide el índice
        // 0: la clave configurada no produjo esa dirección.
        let xpub = parse_account_xpub(ZPUB).expect("zpub válida");
        let err = check_stored_address(&xpub, 0, "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g")
            .expect_err("índice 0 con la dirección del índice 1");
        let msg = format!("{}", err);
        assert!(
            msg.contains("índice 0"),
            "debe mencionar el índice: {}",
            msg
        );
    }

    #[test]
    fn has_transactions_detecta_transacciones() {
        // Transacciones confirmadas y de mempool: suma > 0.
        let json = serde_json::json!({
            "chain_stats": { "tx_count": 2 },
            "mempool_stats": { "tx_count": 1 }
        });
        assert_eq!(has_transactions(&json), Some(true));
    }

    #[test]
    fn has_transactions_sin_transacciones() {
        // Todos los contadores a cero: la dirección no ha recibido nada.
        let json = serde_json::json!({
            "chain_stats": { "tx_count": 0 },
            "mempool_stats": { "tx_count": 0 }
        });
        assert_eq!(has_transactions(&json), Some(false));
    }

    #[test]
    fn has_transactions_devuelve_none_si_faltan_campos() {
        // Respuestas incompletas o mal formadas: None, no un fallo.
        assert_eq!(has_transactions(&serde_json::json!({})), None);
        assert_eq!(
            has_transactions(&serde_json::json!({ "chain_stats": { "tx_count": 1 } })),
            None
        );
        assert_eq!(
            has_transactions(&serde_json::json!({
                "chain_stats": { "tx_count": "x" },
                "mempool_stats": { "tx_count": 0 }
            })),
            None
        );
    }

    #[test]
    fn uri_bip21_y_qr_en_mayusculas() {
        let a = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
        assert_eq!(bip21_uri(a), format!("bitcoin:{}", a));
        assert_eq!(qr_payload(a), "BITCOIN:BC1QCR8TE4KR609GCAWUTMRZA0J4XV80JY8Z306FYU");
    }

    #[test]
    fn qr_svg_con_colores() {
        let svg = qr_svg(&qr_payload("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu")).unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("#13202E"));
        assert!(svg.contains("#FFFFFF"));
    }
}
