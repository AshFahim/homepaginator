#!/usr/bin/env node
/**
 * Public homepage performance budget (web-performance-optimization skill):
 *  - JS downloaded by a public page (gzip) ≤ 60 KB
 *  - CSS downloaded (gzip) ≤ 20 KB
 *  - no editor / dashboard / DnD / Monaco / form code in the public route
 *
 * Usage: node scripts/check-public-bundle.mjs http://localhost:4173/u/<username>
 * (run against a production build: `npm run build && node build`).
 */
import { chromium } from 'playwright';
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { join } from 'node:path';

const url = process.argv[2];
if (!url) {
	console.error('usage: check-public-bundle.mjs <public homepage URL>');
	process.exit(2);
}
const BUDGET_JS = 60 * 1024;
const BUDGET_CSS = 20 * 1024;
const FORBIDDEN = [
	['is-dnd-shadow-item', 'drag-and-drop library'],
	['MonacoEnvironment', 'Monaco editor'],
	['ed-canvas-scroll', 'editor canvas'],
	['Superforms', 'form library'],
	['mode-watcher', 'dashboard theme switcher']
];

const browser = await chromium.launch();
const page = await browser.newPage();
const assets = new Set();
page.on('response', (r) => {
	const u = new URL(r.url());
	if (u.origin === new URL(url).origin && /\.(js|css)$/.test(u.pathname)) assets.add(u.pathname);
});
const res = await page.goto(url, { waitUntil: 'networkidle' });
if (!res || res.status() !== 200) {
	console.error(`page returned ${res?.status()}`);
	process.exit(1);
}
await browser.close();

let js = 0;
let css = 0;
const problems = [];
const rows = [];
for (const path of assets) {
	const content = readFileSync(join('build/client', path));
	const gz = gzipSync(content, { level: 9 }).length;
	if (path.endsWith('.js')) js += gz;
	else css += gz;
	rows.push([path, gz]);
	const text = content.toString('utf8');
	for (const [marker, what] of FORBIDDEN)
		if (text.includes(marker)) problems.push(`${path} contains ${what} (${marker})`);
}
rows.sort((a, b) => b[1] - a[1]);
for (const [p, gz] of rows) console.log(`${(gz / 1024).toFixed(1).padStart(7)} KB  ${p}`);
console.log(`\nJS  ${(js / 1024).toFixed(1)} KB gzip (budget ${BUDGET_JS / 1024} KB)`);
console.log(`CSS ${(css / 1024).toFixed(1)} KB gzip (budget ${BUDGET_CSS / 1024} KB)`);
if (js > BUDGET_JS) problems.push('JS budget exceeded');
if (css > BUDGET_CSS) problems.push('CSS budget exceeded');
if (problems.length) {
	console.error('\nFAIL:\n  ' + problems.join('\n  '));
	process.exit(1);
}
console.log('\nOK');
