#!/usr/bin/env node
// ============================================================================
// Merge screen-level i18n part files into the per-locale generated catalogs.
// ----------------------------------------------------------------------------
// Part files live in lib/i18n/generated/_parts/<name>.json and are authored as
//   { "<namespace>.<key>": { "vi": "…", "en": "…", "ja": "…", … } }
// i.e. one entry per string, all locales side by side — that shape is what a
// human (or a translator) can actually review. The runtime instead wants one
// flat { key: string } catalog PER locale, which is what generated/<loc>.json
// holds. This script does that transposition.
//
// Usage:
//   node scripts/merge-i18n-parts.mjs dossier            # merge one part
//   node scripts/merge-i18n-parts.mjs dossier pipeline   # merge several
//   node scripts/merge-i18n-parts.mjs --all              # merge every part
//
// Named parts (not --all) is the default on purpose: the generated catalogs
// have been hand-touched since some parts were written, so replaying every
// part would silently revert those edits. Merging is additive per key — a key
// present in the part overwrites the same key in the catalog, everything else
// is left alone.
// ============================================================================

import { readFileSync, writeFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE       = dirname(fileURLToPath(import.meta.url));
const GENERATED  = resolve(HERE, '..', 'lib', 'i18n', 'generated');
const PARTS_DIR  = join(GENERATED, '_parts');
const LOCALES    = ['vi', 'en', 'ja', 'ko', 'zh'];

const args = process.argv.slice(2);
if (args.length === 0) {
  console.error('usage: merge-i18n-parts.mjs <part-name…> | --all');
  process.exit(1);
}

const partNames = args.includes('--all')
  ? readdirSync(PARTS_DIR).filter((f) => f.endsWith('.json')).map((f) => f.replace(/\.json$/, ''))
  : args;

// key -> { locale -> text }
const merged = {};
for (const name of partNames) {
  const path = join(PARTS_DIR, `${name}.json`);
  const part = JSON.parse(readFileSync(path, 'utf8'));
  for (const [key, byLocale] of Object.entries(part)) {
    merged[key] = { ...(merged[key] ?? {}), ...byLocale };
  }
}

let added = 0;
let updated = 0;
for (const locale of LOCALES) {
  const path = join(GENERATED, `${locale}.json`);
  const catalog = JSON.parse(readFileSync(path, 'utf8'));
  for (const [key, byLocale] of Object.entries(merged)) {
    // Fall back to VI when a locale is missing from the part, so a half-
    // translated part can never blank a string out at runtime.
    const text = byLocale[locale] ?? byLocale.vi;
    if (text === undefined) continue;
    if (!(key in catalog)) added++;
    else if (catalog[key] !== text) updated++;
    catalog[key] = text;
  }
  // Existing key order is preserved (new keys land at the end) — the catalogs
  // are ~8k keys each, so re-sorting would bury a two-line change in a
  // whole-file diff.
  writeFileSync(path, `${JSON.stringify(catalog, null, 2)}\n`, 'utf8');
}

console.log(
  `merged ${Object.keys(merged).length} key(s) from ${partNames.length} part(s) ` +
  `into ${LOCALES.length} catalogs (${added} added, ${updated} updated across locales)`);
