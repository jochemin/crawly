// Downloads the public Crawly API data the site renders at build time into src/data/snapshot.json.
// Run before `astro build` on the build server: node scripts/snapshot.mjs
// Base URL: CRAWLY_API_BASE (default https://crawly.watch). If the API cannot be reached the previous
// snapshot is kept (exit 0 with a warning) so a build never ends up without data.
import { writeFileSync, renameSync, existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BASE = (process.env.CRAWLY_API_BASE || "https://crawly.watch").replace(/\/$/, "");
const OUT = fileURLToPath(new URL("../src/data/snapshot.json", import.meta.url));
const MIN_COUNTRY_NODES = 20; // countries below this get no page of their own, unless they had one before
// Countries that ever had a page keep it (a published URL must not become a 404): the seed list in the
// repo plus an optional persistent file on the build server (KNOWN_COUNTRIES_FILE), updated here.
const SEED = fileURLToPath(new URL("../src/data/known-countries.json", import.meta.url));
const KNOWN_FILE = process.env.KNOWN_COUNTRIES_FILE;
const REGION = new Intl.DisplayNames(["en"], { type: "region" });
const readList = (p) => { try { return JSON.parse(readFileSync(p, "utf8")); } catch { return []; } };

async function get(path) {
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), 30000);
  try {
    const res = await fetch(BASE + path, { signal: ctrl.signal, headers: { Accept: "application/json" } });
    if (!res.ok) throw new Error(`${path}: HTTP ${res.status}`);
    return await res.json();
  } finally { clearTimeout(t); }
}

// Optional downloads never fail the snapshot: on error they warn and resolve to null.
async function getOptional(path) {
  try {
    return await get(path);
  } catch (e) {
    console.warn(`snapshot: optional ${path} failed (${e.message}), storing null`);
    return null;
  }
}

try {
  const [summary, software, decentralization, features, historyReachable] = await Promise.all([
    get("/api/v2/summary"), get("/api/v2/software"), get("/api/v2/decentralization"),
    get("/api/v2/features"), get("/api/v2/history?metric=reachable&range=1y"),
  ]);
  const known = new Set([...readList(SEED), ...(KNOWN_FILE ? readList(KNOWN_FILE) : [])]);
  for (const c of decentralization.countries ?? []) if (c.nodes >= MIN_COUNTRY_NODES) known.add(c.country);
  const knownCountries = [...known].filter((c) => /^[A-Z]{2}$/.test(c) && REGION.of(c) !== c).sort();
  const countryHistory = {};
  for (const c of decentralization.countries ?? []) {
    if (!known.has(c.country)) continue;
    const h = await get(`/api/v2/history?metric=${encodeURIComponent("country:" + c.country)}&range=90d`);
    countryHistory[c.country] = h.points ?? [];
  }
  const [blocks, propagation] = await Promise.all([
    getOptional("/api/v2/blocks?limit=10"),
    getOptional("/api/v2/propagation?days=7"),
  ]);
  const snap = { generated_at: new Date().toISOString(), source: BASE, min_country_nodes: MIN_COUNTRY_NODES, known_countries: knownCountries,
    summary, software, decentralization, features, blocks, propagation,
    history: { reachable_1y: historyReachable.points ?? [], country_90d: countryHistory } };
  if (!(snap.summary?.reachable > 0)) throw new Error("summary.reachable is empty");
  writeFileSync(OUT + ".tmp", JSON.stringify(snap));
  renameSync(OUT + ".tmp", OUT);
  if (KNOWN_FILE) { writeFileSync(KNOWN_FILE + ".tmp", JSON.stringify(knownCountries)); renameSync(KNOWN_FILE + ".tmp", KNOWN_FILE); }
  console.log(`snapshot: ${snap.summary.reachable} reachable nodes, ${Object.keys(countryHistory).length} countries -> ${OUT}`);
} catch (e) {
  console.warn(`snapshot: WARNING, keeping the previous snapshot (${e.message})`);
  if (!existsSync(OUT)) process.exit(1);
}
