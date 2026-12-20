// Checks the dictionaries in src/i18n: every es/eu file must have an English one, no key that
// English lacks, and the same {placeholders}. Missing translations are listed (not an error).
// Usage: node scripts/i18n-check.mjs [--strict]   (--strict: missing translations are errors too)
import { readdirSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { join } from 'node:path';

const dir = new URL('../src/i18n/', import.meta.url).pathname;
const strict = process.argv.includes('--strict');
const load = async (lang, ns) => (await import(pathToFileURL(join(dir, lang, `${ns}.js`)).href)).default;
const ph = (s) => [...String(s).matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');

let errors = 0; let missing = 0;
const enFiles = readdirSync(join(dir, 'en')).filter((f) => f.endsWith('.js'));
for (const lang of ['es', 'eu']) {
  const files = readdirSync(join(dir, lang)).filter((f) => f.endsWith('.js'));
  for (const f of files) if (!enFiles.includes(f)) { console.log(`ERROR ${lang}/${f}: no English file`); errors++; }
  for (const f of enFiles) {
    const ns = f.replace(/\.js$/, '');
    const en = await load('en', ns);
    const tr = files.includes(f) ? await load(lang, ns) : {};
    for (const k of Object.keys(tr)) {
      if (!(k in en)) { console.log(`ERROR ${lang}/${ns}: key "${k}" not in English`); errors++; }
      else if (ph(tr[k]) !== ph(en[k])) { console.log(`ERROR ${lang}/${ns}: placeholders of "${k}" differ`); errors++; }
    }
    const miss = Object.keys(en).filter((k) => !(k in tr));
    if (miss.length) { console.log(`missing ${lang}/${ns}: ${miss.length} keys`); missing += miss.length; }
  }
}
console.log(`i18n: ${errors} errors, ${missing} missing translations`);
process.exit(errors || (strict && missing) ? 1 : 0);
