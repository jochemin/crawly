// Insignia de estado SVG estilo shields.io para operadores de nodos:
// GET /api/v2/badge/{address} devuelve una imagen que se puede incrustar
// en una web o en un README de GitHub. La generación del SVG y el
// escapado XML son funciones puras (cubiertas por los tests).

use axum::extract::Path;
use axum::http::header;
use axum::response::{IntoResponse, Response};

use crate::common::parse_user_agent;
use crate::db::Database;

// Color de fondo de la parte izquierda ("bitcoin node")
const COLOR_LEFT: &str = "#3b3f46";
// Anchura aproximada de un carácter a font-size 11
const CHAR_WIDTH: u32 = 7;
// Relleno a cada lado del texto, en píxeles
const PADDING: u32 = 12;
// Alto de la insignia, en píxeles
const HEIGHT: u32 = 20;
// Radio de las esquinas, en píxeles
const RADIUS: u32 = 3;

/// Escapa los caracteres que romperían el XML de la insignia:
/// &, <, > y ".
fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Color de la parte derecha según el estado.
fn status_color(status: &str) -> &'static str {
    match status {
        "online" => "#2e9e5b",
        "offline" => "#c0392b",
        _ => "#7f8c8d",
    }
}

/// Anchura de la mitad de la insignia que contiene `text`: 7 px por
/// carácter más 12 px de relleno a cada lado.
fn text_width(text: &str) -> u32 {
    (text.chars().count() as u32) * CHAR_WIDTH + 2 * PADDING
}

/// Genera el SVG completo de la insignia. `right` es el texto de la parte
/// derecha y `status` determina su color. La etiqueta <title> se añade
/// después con `with_title`, porque necesita la dirección.
fn render_badge(status: &str, right: &str) -> String {
    let left = "bitcoin node";
    let left_w = text_width(left);
    let right_w = text_width(right);
    let total_w = left_w + right_w;

    format!(
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\"",
            " role=\"img\" aria-label=\"bitcoin node status badge\">\n",
            "<clipPath id=\"crawly-badge\">\n",
            "  <rect width=\"{w}\" height=\"{h}\" rx=\"{r}\"/>\n",
            "</clipPath>\n",
            "<g clip-path=\"url(#crawly-badge)\">\n",
            "  <rect width=\"{lw}\" height=\"{h}\" fill=\"{left_color}\"/>\n",
            "  <rect x=\"{lw}\" width=\"{rw}\" height=\"{h}\" fill=\"{status_color}\"/>\n",
            "</g>\n",
            "<g fill=\"#ffffff\" font-family=\"Verdana,DejaVu Sans,sans-serif\"",
            " font-size=\"11\">\n",
            "  <text x=\"{lx}\" y=\"14\" text-anchor=\"middle\">{left_text}</text>\n",
            "  <text x=\"{rx}\" y=\"14\" text-anchor=\"middle\">{right_text}</text>\n",
            "</g>\n",
            "</svg>\n"
        ),
        w = total_w,
        h = HEIGHT,
        r = RADIUS,
        lw = left_w,
        rw = right_w,
        lx = left_w / 2,
        rx = left_w + right_w / 2,
        left_color = COLOR_LEFT,
        status_color = status_color(status),
        left_text = escape_xml(left),
        right_text = escape_xml(right),
    )
}

/// Inserta la etiqueta <title> (nombre accesible) justo después de la
/// etiqueta de apertura <svg>.
fn with_title(svg: &str, address: &str, status: &str) -> String {
    let title = format!(
        "<title>Crawly: {} {}</title>",
        escape_xml(address),
        escape_xml(status)
    );
    match svg.find('>') {
        Some(idx) => format!("{}{}{}", &svg[..=idx], title, &svg[idx + 1..]),
        None => svg.to_string(),
    }
}

/// Texto de la parte derecha de un nodo en línea: cliente abreviado
/// (Core/Knots) y versión sin el ".0" final, p. ej. "online · Knots 29.2".
fn online_label(soft: &str) -> String {
    let parsed = parse_user_agent(soft);
    let client = match parsed.client.as_str() {
        "Bitcoin Core" => "Core",
        "Bitcoin Knots" => "Knots",
        _ => "",
    };
    let version = parsed.version.strip_suffix(".0").unwrap_or(&parsed.version);
    match (client.is_empty(), version.is_empty()) {
        (false, false) => format!("online · {} {}", client, version),
        (true, false) => format!("online · {}", version),
        (false, true) => format!("online · {}", client),
        (true, true) => "online".to_string(),
    }
}

/// Recorta la dirección que se repite en el <title> (máx. 100 caracteres).
fn short_address(address: &str) -> String {
    address.chars().take(100).collect()
}

/// GET /api/v2/badge/{address} — insignia SVG con el estado del nodo.
/// Devuelve siempre 200: si el nodo no existe o falla la BD, la insignia
/// se muestra como "unknown" en vez de dar un error.
pub async fn badge_api(
    axum::Extension(db): axum::Extension<std::sync::Arc<Database>>,
    Path(address): Path<String>,
) -> Response {
    let address = crate::normalize_node_address(&address);

    let node = match db.find_node_by_address(&address).await {
        Ok(node) => node,
        Err(e) => {
            tracing::warn!("[Badge] Error de BD al buscar '{}': {}", address, e);
            None
        }
    };

    let (status, right) = match node {
        // En línea: mismo criterio que la app y /api/v2/node (incoming = true).
        // Un fallo pasajero no basta para marcarlo caído: incoming cae tras 3.
        Some(node) if node.incoming == Some(true) => {
            let soft = node.soft.unwrap_or_default();
            ("online", online_label(&soft))
        }
        Some(_) => ("offline", "offline".to_string()),
        None => ("unknown", "not found".to_string()),
    };

    let svg = with_title(&render_badge(status, &right), &short_address(&address), status);
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
            // El SVG se sirve desde crawly.watch: sin scripts ni recursos externos.
            (header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        svg,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_xml_escapa_los_caracteres_peligrosos() {
        assert_eq!(escape_xml("&"), "&amp;");
        assert_eq!(escape_xml("<"), "&lt;");
        assert_eq!(escape_xml(">"), "&gt;");
        assert_eq!(escape_xml("\""), "&quot;");
        assert_eq!(
            escape_xml("a & b <c> \"d\""),
            "a &amp; b &lt;c&gt; &quot;d&quot;"
        );
        assert_eq!(escape_xml("sin nada raro"), "sin nada raro");
    }

    #[test]
    fn render_badge_estado_online() {
        let svg = render_badge("online", "online · 29.0");
        assert!(svg.starts_with("<svg"));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("#2e9e5b"), "debe llevar el verde de online");
        assert!(svg.contains("bitcoin node"));
        assert!(svg.contains("online · 29.0"));
    }

    #[test]
    fn render_badge_estado_offline() {
        let svg = render_badge("offline", "offline");
        assert!(svg.starts_with("<svg"));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("#c0392b"), "debe llevar el rojo de offline");
        assert!(svg.contains("offline"));
        assert!(!svg.contains("#2e9e5b"));
    }

    #[test]
    fn render_badge_estado_desconocido() {
        let svg = render_badge("unknown", "not found");
        assert!(svg.starts_with("<svg"));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("#7f8c8d"), "debe llevar el gris de unknown");
        assert!(svg.contains("not found"));
    }

    #[test]
    fn with_title_coloca_el_title_tras_la_apertura_svg() {
        let svg = render_badge("online", "online");
        let svg = with_title(&svg, "1.2.3.4", "online");
        let apertura = svg.find('>').expect("etiqueta <svg>");
        let title = &svg[apertura + 1..];
        assert!(
            title.starts_with("<title>Crawly: 1.2.3.4 online</title>"),
            "el title debe ir justo tras <svg>: {}",
            title
        );
    }

    #[test]
    fn with_title_escapa_la_direccion() {
        let svg = render_badge("unknown", "not found");
        let svg = with_title(&svg, "a<b>&\"c\"", "unknown");
        assert!(svg.contains("<title>Crawly: a&lt;b&gt;&amp;&quot;c&quot; unknown</title>"));
    }

    #[test]
    fn online_label_abrevia_cliente_y_version() {
        assert_eq!(online_label("/Satoshi:29.2.0/"), "online · Core 29.2");
        assert_eq!(online_label("/Satoshi:29.2.0/Knots:20251110/"), "online · Knots 29.2");
        assert_eq!(online_label(""), "online");
    }

    #[test]
    fn short_address_recorta() {
        assert_eq!(short_address(&"a".repeat(300)).len(), 100);
        assert_eq!(short_address("1.2.3.4"), "1.2.3.4");
    }
}
