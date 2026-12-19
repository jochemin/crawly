// Static sitemap of the public pages, with absolute URLs from the configured site.
import { snapshot, countryName, slug, pageCountries } from '../lib/snapshot.js';

const STATIC_PAGES = ['/', '/nodes', '/software', '/decentralization', '/how-many-bitcoin-nodes', '/blocks', '/check', '/methodology', '/donate', '/app'];

export function GET({ site }) {
  const base = site ? site.origin : 'https://example.invalid';
  const lastmod = String(snapshot.generated_at ?? '').slice(0, 10); // YYYY-MM-DD

  const paths = [
    ...STATIC_PAGES,
    ...pageCountries().map((c) => `/nodes/${slug(countryName(c.country))}`),
    ...(snapshot.software.clients ?? [])
      .filter((c) => c.nodes >= 20)
      .map((c) => `/software/${slug(c.client)}`),
  ];

  const urls = paths
    .map((path) => `  <url><loc>${base}${path}</loc><lastmod>${lastmod}</lastmod></url>`)
    .join('\n');
  const xml =
    `<?xml version="1.0" encoding="UTF-8"?>\n` +
    `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
  return new Response(xml, { headers: { 'content-type': 'application/xml' } });
}