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
