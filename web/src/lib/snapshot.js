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

/** Countries that get their own page, biggest first: those with enough nodes now, plus every country
 *  that ever had a page (snapshot.known_countries), so a published URL never turns into a 404 when a
 *  country dips below the threshold. A known country missing from today's data shows 0 nodes. */
export const pageCountries = () => {
  const known = new Set(snapshot.known_countries ?? []);
  const all = snapshot.decentralization.countries ?? [];
  const list = all.filter((c) => c.nodes >= snapshot.min_country_nodes || known.has(c.country));
  const have = new Set(list.map((c) => c.country));
  for (const code of [...known].sort()) if (!have.has(code)) list.push({ country: code, nodes: 0, share: 0 });
  return list;
};
