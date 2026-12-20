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
const TAG = document.documentElement.dataset.intl || 'en-US';
let texts = {};
try { texts = JSON.parse(document.getElementById('i18n-client')?.textContent || '{}'); } catch { texts = {}; }
/** Text for a browser script: T('error.api'), T('time.minAgo', { n: 4 }). Keys come from Base's `client` prop. */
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
    : new Intl.NumberFormat(TAG, { style: 'percent', maximumFractionDigits: digits }).format(Number(n) / 100);

/** "4 min ago" in the page language, from an ISO time. */
export function timeAgo(iso) {
  const min = Math.round((Date.now() - new Date(iso).getTime()) / 60000);
  if (min < 1) return T('time.justNow');
  if (min < 60) return T('time.minAgo', { n: min });
  if (min < 48 * 60) return T('time.hAgo', { n: Math.round(min / 60) });
  return T('time.dAgo', { n: Math.round(min / 1440) });
}
