import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { createAndOpen, register } from './helpers.ts';

async function audit(page: import('@playwright/test').Page, exclude: string[] = []) {
	let builder = new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa']);
	for (const e of exclude) builder = builder.exclude(e);
	const results = await builder.analyze();
	const serious = results.violations.filter(
		(v) => v.impact === 'serious' || v.impact === 'critical'
	);
	expect(
		serious.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)
	).toEqual([]);
}

test('dashboard, editor and public page have no serious accessibility violations', async ({
	page,
	browser
}) => {
	const user = await register(page);
	await audit(page);
	const id = await createAndOpen(page, 'A11y');
	// The canvas renders the user's own design; its colours are their choice (the editor warns on low contrast).
	await audit(page, ['.ed-viewport']);
	await page.request.patch(`/api/homepages/${id}`, { data: { visibility: 'public' } });
	await page.request.post(`/api/homepages/${id}/publish`, { data: {} });
	const visitor = await (await browser.newContext()).newPage();
	await visitor.goto(`/u/${user.username}`);
	await audit(visitor);
});
