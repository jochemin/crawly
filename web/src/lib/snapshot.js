// Build-time data (src/data/snapshot.json, refreshed by scripts/snapshot.mjs before each build).
// Use it to render real numbers into the HTML so search engines and visitors see them before the
// browser script fetches the live values. Server-side only: formatting is fixed to en-US.
import snapshot from "../data/snapshot.json";

export { snapshot };

const NUM = new Intl.NumberFormat("en-US");
export const n = (v) => (v == null || Number.isNaN(Number(v)) ? "–" : NUM.format(Number(v)));
export const pct = (v, digits = 1) =>
  v == null || Number.isNaN(Number(v)) ? "–" : `${Number(v).toFixed(digits)}%`;

/** "17 December 2026" from the snapshot time (UTC). */
export const asOf = (iso = snapshot.generated_at) =>
  new Date(iso).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });

const REGION = new Intl.DisplayNames(["en"], { type: "region" });
/** English country name for an ISO 3166 code ("DE" -> "Germany"). */
export const countryName = (code) => { try { return REGION.of(code) || code; } catch { return code; } };

/** URL slug: "United States" -> "united-states", "Bitcoin Knots" -> "bitcoin-knots". */
export const slug = (s) => String(s).normalize("NFKD").replace(/[̀-ͯ]/g, "").toLowerCase()
  .replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

/** Countries that get their own page (enough nodes to be meaningful), biggest first. */
export const pageCountries = () =>
  (snapshot.decentralization.countries ?? []).filter((c) => c.nodes >= snapshot.min_country_nodes);
