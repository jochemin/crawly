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

export const formatNumber = (n) =>
  n == null || Number.isNaN(Number(n)) ? '–' : new Intl.NumberFormat(navigator.language).format(Number(n));

export const formatPct = (n, digits = 1) =>
  n == null || Number.isNaN(Number(n))
    ? '–'
    : new Intl.NumberFormat(navigator.language, { style: 'percent', maximumFractionDigits: digits }).format(Number(n) / 100);
