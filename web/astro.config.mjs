import { defineConfig } from 'astro/config';

// Static site. The pages are built once and read live data from the Crawly API
// in the browser (same origin: /api/... is proxied to the backend by nginx).
export default defineConfig({
  site: process.env.SITE_URL || 'https://example.invalid',
  output: 'static',
  trailingSlash: 'never',
  build: { format: 'file' },
});
