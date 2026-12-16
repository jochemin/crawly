# Crawly web design

The website follows the app's "survey sheet" system: read ../mobile/DESIGN.md first. Same tokens
(src/styles/global.css as CSS variables, light/dark from prefers-color-scheme), same Barlow fonts
(public/fonts), same words rules (sentence case, English, no eyebrows, no arrows after links).

Web-specific rules:
- Stack: Astro static pages (src/pages/*.astro, layout src/layouts/Base.astro). No UI framework,
  no chart library, no CSS framework, no new npm dependencies. Interactivity = small inline
  <script> blocks (Astro bundles them) using src/lib/api.js.
- Every page has real explanatory text rendered at build time (good for search engines), and the
  live figures are filled in by the browser from the API. Before data arrives show "–", never fake
  numbers. If the API fails, say what failed: "Couldn't reach the Crawly server. Reload to retry."
- Data comes ONLY from the public API documented in ../backend/API.md, same origin (`/api/...`).
- Content width max 1080px; on wide screens use two columns where it helps (chart + legend,
  list + explanation). Mobile first: everything must work at 360px wide.
- Charts: inline SVG drawn by hand (see the app's LineChart rules): monotone line 2px signal,
  area gradient, 3 guides, values right edge, dates under the axis, hover = hairline + bubble.
  Must have an accessible text alternative (aria-label with the latest value and range).
- Tables for long lists (versions, countries, providers): semantic <table>, numbers right-aligned
  with tabular figures, hairline row separators, sticky header on long tables.
- Never publish IP addresses of nodes that only connect to Crawly (non-listening). Listening node
  addresses may appear only where the API already returns them.
- Accessibility: semantic headings in order, visible focus (2px signal outline), contrast AA,
  everything usable by keyboard.

## Franja oscura y lenguaje de puntos (rediseño 2026-12-16, Claude)
- Las páginas con datos abren con una **franja oscura** a todo el ancho (`.band`, en global.css): el «mar» de la portada. Dentro, un titular que es una frase con la cifra dentro (no número grande con etiqueta) y una visualización en canvas.
- **Un punto = 10 nodos** en toda la web (portada, Software). No cambiarlo por página.
- Colores con significado: naranja `#F2900F` = nodos situables / Bitcoin Core con soporte; naranja hueco = sin parches de seguridad; violeta `#A989F0` = Tor/I2P (sin ubicación); turquesa `#3CC7B5` = Bitcoin Knots.
- Mapa: `src/data/world-grid.json` (Natural Earth 1:50m, cuadrícula de 1,5°, pesos por población de las ciudades). Se regenera con el script de la sesión; no editar a mano. El reparto dentro de un país es aproximado: la API solo da el país.
- Una sola animación (barrido del mapa de la portada); respeta `prefers-reduced-motion`.
- Sin mayúsculas en etiquetas; sin librerías.
- Estilos de página: `<style is:global>` cuando el contenido se crea con JavaScript (el ámbito de Astro no llega a esos elementos).
