import { readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';

const generation = spawnSync(process.execPath, ['scripts/generate-catalog.mjs', '--check'], { encoding: 'utf8' });
assert.equal(generation.status, 0, generation.stdout + generation.stderr);
const specs = JSON.parse(readFileSync('catalog/components.json', 'utf8'));
const api = JSON.parse(readFileSync('catalog/api.json', 'utf8'));
assert.equal(specs.length, 68, 'DaisyUI 5.8.3 family coverage changed');
assert.equal(new Set(specs.map(spec => spec.slug)).size, 68, 'Duplicate family slugs');
assert.equal(new Set(specs.map(spec => spec.name)).size, 68, 'Duplicate root component names');
const files = specs.map(spec => spec.slug.replaceAll('-', '_') + '.rs').sort();
assert.deepEqual(readdirSync('demo/src/examples').filter(file => file !== 'mod.rs').sort(), files, 'Example coverage differs from catalog');
const css = readFileSync('demo/assets/output.css', 'utf8');
let variantCount = 0;
for (const spec of specs) {
  const entry = api.find(entry => entry.slug === spec.slug);
  assert.ok(entry?.apis.length, `No API reference for ${spec.name}`);
  for (const part of [spec, ...spec.parts]) {
    if (part.base && spec.slug !== 'calendar') assert.ok(css.includes('.' + part.base), `Missing CSS for ${part.base}`);
    for (const className of Object.values(part.variants)) {
      assert.ok(css.includes('.' + className), `Missing CSS variant ${className}`);
      variantCount++;
    }
  }
  for (const className of Object.values(spec.manual_variants || {})) assert.ok(css.includes('.' + className), `Missing manual CSS variant ${className}`);
  const example = readFileSync(entry.example, 'utf8');
  assert.ok(example.includes('#[component]') && example.includes('fn Example('), `${spec.name} example is not compiled`);
  assert.ok(!example.includes('todo!') && !example.includes('unimplemented!'), `${spec.name} has a placeholder example`);
}
const colophon = readFileSync('demo/assets/colophon.html', 'utf8');
assert.ok(!colophon.includes('<script'), 'Colophon must be readable without scripts');
for (const credit of ['fuzzycloud.in', 'kunjan.in', 'tailyew', 'dioxuslabs.com', 'daisyui.com', 'tailwindcss.com']) assert.ok(colophon.includes(credit), `Missing credit: ${credit}`);
const app = readFileSync('demo/src/main.rs', 'utf8');
assert.ok(app.includes('/components/:slug'), 'Individual component routes are required');
assert.ok(app.includes('HashHistory'), 'Static-host-compatible history is required');
console.log(`Docs consistent: ${specs.length} families, ${variantCount} generated variants, native props/parts, compiled examples, CSS coverage, routes, and attribution.`);
