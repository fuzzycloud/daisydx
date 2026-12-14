import { access, copyFile, mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { resolve, relative, sep } from 'node:path';
import assert from 'node:assert/strict';

// Finalize only DX's production bundle. Development and native builds keep
// their own asset handling. No generated output belongs in the source tree.
const directory = resolve('target/dx/daisydx-demo/release/web/public');
const site = 'https://fuzzycloud.github.io/daisydx/';
const repository = 'https://github.com/fuzzycloud/daisydx';
let html = await readFile(resolve(directory, 'index.html'), 'utf8');
const startupAssets = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map(match => match[1]);
assert.ok(startupAssets.some(url => url.endsWith('.js')), 'Missing app bootstrap script');
for (const asset of startupAssets) {
  const url = new URL(asset, site);
  assert.equal(url.origin, new URL(site).origin, `Unexpected asset host: ${asset}`);
  assert.ok(url.pathname.startsWith('/daisydx/'), `Asset escapes the Pages base path: ${asset}`);
  await access(resolve(directory, decodeURIComponent(url.pathname.slice('/daisydx/'.length))));
}

async function files(path) {
  const entries = await readdir(path, { withFileTypes: true });
  return (await Promise.all(entries.map(entry => entry.isDirectory()
    ? files(resolve(path, entry.name)) : [resolve(path, entry.name)]))).flat();
}
const assets = await files(directory);
assert.ok(assets.some(path => path.endsWith('.wasm')), 'Missing WebAssembly bundle');
assert.ok(assets.some(path => path.endsWith('.css')), 'Missing generated CSS');

// Idempotent so a local re-run verifies the same output without duplicating tags.
html = html.replace(/\n?\s*<!-- daisydx:metadata:start -->[\s\S]*?<!-- daisydx:metadata:end -->/g, '')
  .replace(/\n?\s*<!-- daisydx:noscript:start -->[\s\S]*?<!-- daisydx:noscript:end -->/g, '')
  .replace(/<html(?: lang="[^"]*")?>/, '<html lang="en">');
const description = 'Typed DaisyUI components for Dioxus: 68 component families, live examples, and modular platform support.';
const structured = { '@context': 'https://schema.org', '@type': 'SoftwareSourceCode', name: 'DaisyDx', description, url: site, codeRepository: repository, programmingLanguage: 'Rust' };
const metadata = `\n<!-- daisydx:metadata:start -->
<meta name="description" content="${description}">
<link rel="canonical" href="${site}">
<meta property="og:type" content="website">
<meta property="og:title" content="DaisyDx — DaisyUI for Dioxus">
<meta property="og:description" content="${description}">
<meta property="og:url" content="${site}">
<script type="application/ld+json">${JSON.stringify(structured)}</script>
<!-- daisydx:metadata:end -->\n`;
html = html.replace('</head>', `${metadata}</head>`);
html = html.replace('</body>', `\n<!-- daisydx:noscript:start -->
<noscript><p>This interactive component catalog needs JavaScript. Read the <a href="${repository}#documentation-and-local-development">setup guide</a> or the <a href="${site}colophon/">static colophon</a>.</p><p>With credit to <a href="https://fuzzycloud.in/">Fuzzy Cloud</a> and <a href="https://kunjan.in/">Kunjan Dalal</a>.</p></noscript>
<!-- daisydx:noscript:end -->\n</body>`);
await writeFile(resolve(directory, 'index.html'), html);

// Preserve the asset! URL used by the app, and provide a stable public colophon.
const colophon = await readFile('demo/assets/colophon.html', 'utf8');
assert.ok(!colophon.includes('<script'), 'The static colophon must not require JavaScript');
for (const url of ['https://fuzzycloud.in/', 'https://kunjan.in/', repository, `${site}colophon/`]) {
  assert.ok(colophon.includes(url), `Missing colophon identity or attribution: ${url}`);
}
await mkdir(resolve(directory, 'colophon'), { recursive: true });
await writeFile(resolve(directory, 'colophon/index.html'), colophon);
await copyFile('THIRD_PARTY_NOTICES.md', resolve(directory, 'third-party-notices.txt'));
await writeFile(resolve(directory, '.nojekyll'), '');
await writeFile(resolve(directory, 'robots.txt'), `User-agent: *\nAllow: /daisydx/\nSitemap: ${site}sitemap.xml\n`);
await writeFile(resolve(directory, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${site}</loc></url><url><loc>${site}colophon/</loc></url></urlset>\n`);
for (const path of await files(directory)) {
  const local = relative(directory, path);
  assert.ok(!local.startsWith(`..${sep}`), 'Output escapes the site directory');
}
console.log(`Pages bundle verified at ${site}: ${new Set(startupAssets).size} bootstrap assets, WASM/CSS, canonical metadata, static colophon, notices, and sitemap.`);
