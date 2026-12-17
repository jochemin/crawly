// Static sitemap of the public pages, with absolute URLs from the configured site.
const PAGES = ['/', '/software', '/decentralization', '/check', '/methodology', '/donate', '/app'];

export function GET({ site }) {
  const base = site ? site.origin : 'https://example.invalid';
  const urls = PAGES.map((path) => `  <url><loc>${base}${path}</loc></url>`).join('\n');
  const xml =
    `<?xml version="1.0" encoding="UTF-8"?>\n` +
    `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
  return new Response(xml, { headers: { 'content-type': 'application/xml' } });
}