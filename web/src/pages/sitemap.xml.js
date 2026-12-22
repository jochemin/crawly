// Static sitemap of the public pages in every language, with hreflang alternates.
import { snapshot, countryName, slug, pageCountries } from '../lib/snapshot.js';
import { LOCALES, lp } from '../i18n/index.js';

const STATIC_PAGES = ['/', '/nodes', '/software', '/core-vs-knots', '/decentralization', '/how-many-bitcoin-nodes', '/blocks', '/check', '/methodology', '/donate', '/app', '/data'];

export function GET({ site }) {
  const base = site ? site.origin : 'https://example.invalid';
  const lastmod = String(snapshot.generated_at ?? '').slice(0, 10); // YYYY-MM-DD

  // English paths; country and client slugs stay in English in every language.
  const paths = [
    ...STATIC_PAGES,
    ...pageCountries().map((c) => `/nodes/${slug(countryName(c.country))}`),
    ...(snapshot.software.clients ?? [])
      .filter((c) => c.nodes >= 20)
      .map((c) => `/software/${slug(c.client)}`),
  ];

  const urls = paths.flatMap((path) => {
    const alts = LOCALES.map((l) => `    <xhtml:link rel="alternate" hreflang="${l}" href="${base}${lp(l, path)}"/>`)
      .concat(`    <xhtml:link rel="alternate" hreflang="x-default" href="${base}${path}"/>`)
      .join('\n');
    return LOCALES.map((l) =>
      `  <url>\n    <loc>${base}${lp(l, path)}</loc>\n    <lastmod>${lastmod}</lastmod>\n${alts}\n  </url>`);
  }).join('\n');
  const xml =
    `<?xml version="1.0" encoding="UTF-8"?>\n` +
    `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls}\n</urlset>\n`;
  return new Response(xml, { headers: { 'content-type': 'application/xml' } });
}
