// Languages of the website. English is the default and keeps the unprefixed URLs (/software);
// the others live under /es/... and /eu/... . The app stays in English only.
//
// Texts live in src/i18n/<lang>/<namespace>.js (one namespace per page or component, plus
// "common" for the header and footer). Each file exports a flat object { key: 'text' }.
// A key missing in es/eu falls back to English, so a page can be translated bit by bit.
// Placeholders: 'Half of the nodes in {s} s' -> t('key', { s: '0.6' }).
export const LOCALES = ['en', 'es', 'eu'];
export const DEFAULT_LOCALE = 'en';
export const LOCALE_NAMES = { en: 'English', es: 'Español', eu: 'Euskara' };
/** BCP 47 tag used for Intl formatting and <html lang>. */
export const INTL = { en: 'en-US', es: 'es-ES', eu: 'eu-ES' };
/** Other languages (for getStaticPaths of the /[lang]/ routes). */
export const OTHER_LOCALES = LOCALES.filter((l) => l !== DEFAULT_LOCALE);
export const langPaths = () => OTHER_LOCALES.map((lang) => ({ params: { lang } }));

const files = import.meta.glob('./*/*.js', { eager: true });
const dict = (lang, ns) => files[`./${lang}/${ns}.js`]?.default ?? {};

const fill = (s, vars) => (vars ? String(s).replace(/\{(\w+)\}/g, (m, k) => (k in vars ? vars[k] : m)) : s);

/** t = useT(lang, 'methodology'); t('intro') — falls back to English, then to the key itself. */
export function useT(lang, ns) {
  const own = dict(lang, ns);
  const en = dict(DEFAULT_LOCALE, ns);
  return (key, vars) => fill(own[key] ?? en[key] ?? key, vars);
}

/** All texts of a namespace for a language (English filled in), e.g. to hand to a browser script. */
export const allTexts = (lang, ns) => ({ ...dict(DEFAULT_LOCALE, ns), ...dict(lang, ns) });

/**
 * Texts for browser scripts: the "js.*" keys of a namespace as escaped JSON. Put in the page or component:
 *   <script type="application/json" data-i18n set:html={jsTexts(lang, 'blocks')} />
 * and read them in the script with T('js.key') from lib/api.js.
 */
export const jsTexts = (lang, ns) => JSON.stringify(
  Object.fromEntries(Object.entries(allTexts(lang, ns)).filter(([k]) => k.startsWith('js.'))),
).replace(/</g, '\\u003c');

/** Localized path: lp('es', '/software') -> '/es/software'; lp('en', '/') -> '/'. */
export function lp(lang, path = '/') {
  const p = path.startsWith('/') ? path : `/${path}`;
  if (lang === DEFAULT_LOCALE) return p;
  return p === '/' ? `/${lang}` : `/${lang}${p}`;
}

/** Language of a URL path and the path without it: '/eu/blocks' -> { lang: 'eu', path: '/blocks' }. */
export function splitPath(pathname) {
  const m = pathname.match(/^\/(es|eu)(\/.*)?$/);
  if (!m) return { lang: DEFAULT_LOCALE, path: pathname || '/' };
  return { lang: m[1], path: m[2] || '/' };
}

/** Build-time formatters for a language. */
// Basque year suffix: -eko after years whose last word ends in a consonant
// (bat, bost, hamar, hamabost: yy % 20 in 1, 5, 10, 15), otherwise -ko.
export function euDate(s) {
  return s
    .replace(/(\d{4})\(e\)ko/, (_, y) => y + ([1, 5, 10, 15].includes((y % 100) % 20) ? 'eko' : 'ko'))
    .replace(/\(a\)/g, 'a');
}

export function fmt(lang) {
  const tag = INTL[lang] ?? INTL.en;
  const num = new Intl.NumberFormat(tag);
  const region = new Intl.DisplayNames([tag], { type: 'region' });
  return {
    n: (v) => (v == null || Number.isNaN(Number(v)) ? '–' : num.format(Number(v))),
    dec: (v, digits = 1) =>
      v == null || Number.isNaN(Number(v)) ? '–'
        : new Intl.NumberFormat(tag, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(Number(v)),
    pct: (v, digits = 1) =>
      v == null || Number.isNaN(Number(v)) ? '–'
        : new Intl.NumberFormat(tag, { style: 'percent', minimumFractionDigits: digits, maximumFractionDigits: digits }).format(Number(v) / 100),
    date: (iso) => {
      const s = new Date(iso).toLocaleDateString(tag, { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });
      // ICU writes Basque dates generically ("2026(e)ko abenduaren 17(a)"): pick the right suffixes.
      return lang === 'eu' ? euDate(s) : s;
    },
    country: (code) => { try { return region.of(code) || code; } catch { return code; } },
  };
}
