// Serves /robots.txt with the absolute sitemap URL built from the configured site.
export function GET({ site }) {
  const lines = ['User-agent: *', 'Allow: /', 'Disallow: /api/', ''];
  if (site) lines.push(`Sitemap: ${site.origin}/sitemap.xml`);
  return new Response(lines.join('\n') + '\n', {
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
}