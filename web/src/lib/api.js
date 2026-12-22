// Client-side access to the public Crawly API. Same origin in production
// (nginx proxies /api to the backend); override with PUBLIC_API_BASE for local work.
const BASE = import.meta.env.PUBLIC_API_BASE || '';

export async function api(path, { timeoutMs = 15000 } = {}) {
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetch(BASE + path, { signal: ctrl.signal, headers: { Accept: 'application/json' } });
    const body = await res.json().catch(() => null);
    if (!res.ok) {
      const err = new Error(`HTTP ${res.status}`);
      err.status = res.status;
      err.body = body;
      throw err;
    }
    return body;
  } finally {
    clearTimeout(t);
  }
}

// Page language (set by Base.astro on <html>) and the texts it handed to browser scripts.
export const LANG = document.documentElement.lang || 'en';
const PAGE_TAG = document.documentElement.dataset.intl || 'en-US';
// Some browsers (e.g. Chromium builds with trimmed ICU data) do not know Basque and would format
// eu-ES numbers the English way. Spanish uses the same separators (1.234,5), so fall back to it;
// the Basque percent sign goes in front (% 23,2), handled in formatPct.
const KNOWN = (() => { try { return Intl.NumberFormat.supportedLocalesOf([PAGE_TAG]).length > 0; } catch { return false; } })();
const TAG = KNOWN ? PAGE_TAG : LANG === 'eu' ? 'es-ES' : PAGE_TAG;
/** BCP 47 tag to use for dates and times in browser scripts. */
export const INTL_TAG = TAG;
// Texts come from <script type="application/json" data-i18n> blocks (see jsTexts in i18n/index.js);
// module scripts run after the page is parsed, so all of them are there.
const texts = {};
for (const el of document.querySelectorAll('script[type="application/json"][data-i18n]')) {
  try { Object.assign(texts, JSON.parse(el.textContent || '{}')); } catch { /* ignore */ }
}
/** Text for a browser script: T('error.api'), T('time.minAgo', { n: 4 }). Keys come from the data-i18n blocks of the page. */
export const T = (key, vars) =>
  String(texts[key] ?? key).replace(/\{(\w+)\}/g, (m, k) => (vars && k in vars ? vars[k] : m));

export const formatNumber = (n) =>
  n == null || Number.isNaN(Number(n)) ? '–' : new Intl.NumberFormat(TAG).format(Number(n));

/** Fixed decimals in the page language: formatDecimal(0.63) -> "0.6" / "0,6". */
export const formatDecimal = (n, digits = 1) =>
  n == null || Number.isNaN(Number(n))
    ? '–'
    : new Intl.NumberFormat(TAG, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(Number(n));

export const formatPct = (n, digits = 1) =>
  n == null || Number.isNaN(Number(n))
    ? '–'
    : !KNOWN && LANG === 'eu'
      ? `%\u00a0${new Intl.NumberFormat(TAG, { maximumFractionDigits: digits }).format(Number(n))}`
      : new Intl.NumberFormat(TAG, { style: 'percent', maximumFractionDigits: digits }).format(Number(n) / 100);

/** "4 min ago" in the page language, from an ISO time. */
export function timeAgo(iso) {
  const min = Math.round((Date.now() - new Date(iso).getTime()) / 60000);
  if (min < 1) return T('time.justNow');
  if (min < 60) return T('time.minAgo', { n: min });
  if (min < 48 * 60) return T('time.hAgo', { n: Math.round(min / 60) });
  return T('time.dAgo', { n: Math.round(min / 1440) });
}

// Country names in the page language. Browsers without Basque data would answer in English,
// so Base.astro embeds the build-time names for eu (data-country-names) and they win here.
const embeddedNames = (() => {
  const node = document.querySelector('script[type="application/json"][data-country-names]');
  try { return node ? JSON.parse(node.textContent || '{}') : {}; } catch { return {}; }
})();
/** Like Intl.DisplayNames(..., { type: 'region' }) for the page language: regionNames().of('ES'). */
export function regionNames() {
  let dn = null;
  try { dn = new Intl.DisplayNames([LANG], { type: 'region' }); } catch { /* ignore */ }
  return { of: (code) => embeddedNames[code] ?? dn?.of(code) ?? code };
}
