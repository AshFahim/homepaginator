import { expect, test } from '@playwright/test';
import { createAndOpen, register, waitSaved } from './helpers.ts';

test('publish → visitor sees it; draft edits stay private until republish; restore; unpublish', async ({
	page,
	browser
}) => {
	const user = await register(page);
	const id = await createAndOpen(page, 'Launch page');
	const visitor = await (await browser.newContext()).newPage();

	// Draft only → visitor 404
	expect((await visitor.goto(`/u/${user.username}`))?.status()).toBe(404);

	await page.getByRole('button', { name: 'Publish', exact: true }).click();
	await expect(page.getByRole('heading', { name: /Published/ })).toBeVisible();
	await expect(page.getByText('This homepage is private')).toBeVisible();
	// Private: still 404 for visitors even with the URL.
	expect((await visitor.goto(`/u/${user.username}`))?.status()).toBe(404);
	await page.getByRole('button', { name: 'Anyone with the link' }).click();
	await expect(page.getByText(`/u/${user.username}`)).toBeVisible();
	await page.getByRole('button', { name: 'Done' }).click();

	const res = await visitor.goto(`/u/${user.username}`);
	expect(res?.status()).toBe(200);
	expect(res?.headers()['x-robots-tag']).toBe('noindex, nofollow'); // unlisted
	await expect(visitor.getByRole('link', { name: 'GitHub' })).toBeVisible();
	await expect(visitor.getByRole('search')).toBeVisible();

	// Edit the draft: rename a shortcut.
	await page.locator('[data-node-id="shortcut-github"]').click();
	await page.getByLabel('Title').fill('Code');
	await waitSaved(page);
	await visitor.reload();
	await expect(visitor.getByRole('link', { name: 'GitHub' })).toBeVisible();
	await expect(visitor.getByRole('link', { name: 'Code' })).toHaveCount(0);

	await page.getByRole('button', { name: 'Publish changes' }).click();
	await page.getByRole('button', { name: 'Done' }).click();
	await visitor.reload();
	await expect(visitor.getByRole('link', { name: 'Code' })).toBeVisible();

	// Restore version 1 into the draft (does not publish).
	await page.getByRole('button', { name: 'Version history' }).click();
	await page.getByRole('button', { name: /Version 1/ }).click();
	await expect(page.getByRole('dialog').locator('.hp-root')).toContainText('GitHub');
	await page.getByRole('button', { name: 'Restore to draft' }).click();
	await expect(page.locator('.ed-viewport .hp-root')).toContainText('GitHub');
	await visitor.reload();
	await expect(visitor.getByRole('link', { name: 'Code' })).toBeVisible();

	// Unpublish → 404.
	await page.getByRole('button', { name: 'More publishing options' }).click();
	await page.getByRole('menuitem', { name: 'Unpublish' }).click();
	await expect(page.getByText(/unpublished/i).first()).toBeVisible();
	expect((await visitor.goto(`/u/${user.username}`))?.status()).toBe(404);
	expect(id).toBeTruthy();
});

test('public page works without JavaScript and is cache-friendly', async ({ page, browser }) => {
	const user = await register(page);
	const id = await createAndOpen(page, 'No JS');
	await page.request.patch(`/api/homepages/${id}`, { data: { visibility: 'public' } });
	await page.request.post(`/api/homepages/${id}/publish`, { data: {} });

	const ctx = await browser.newContext({ javaScriptEnabled: false });
	const visitor = await ctx.newPage();
	const res = await visitor.goto(`/u/${user.username}`);
	expect(res?.status()).toBe(200);
	expect(res?.headers()['cache-control']).toBe('public, max-age=0, must-revalidate');
	expect(res?.headers()['etag']).toBeTruthy();
	expect(res?.headers()['x-robots-tag']).toBeUndefined();
	await expect(visitor.getByRole('link', { name: 'GitHub' })).toHaveAttribute(
		'href',
		'https://github.com/'
	);
	await expect(visitor.locator('time').first()).not.toBeEmpty();
	const form = visitor.getByRole('search');
	await expect(form).toHaveAttribute('action', 'https://duckduckgo.com/');
	await ctx.close();
});

test('public page ships no framework JS; the enhancer keeps the clock live', async ({
	page,
	browser
}) => {
	const user = await register(page);
	const id = await createAndOpen(page, 'Lean');
	await page.request.patch(`/api/homepages/${id}`, { data: { visibility: 'public' } });
	await page.request.post(`/api/homepages/${id}/publish`, { data: {} });

	const ctx = await browser.newContext();
	const visitor = await ctx.newPage();
	await visitor.clock.install({ time: new Date('2027-01-01T09:41:00Z') });
	const scripts: string[] = [];
	visitor.on(
		'request',
		(r) => r.resourceType() === 'script' && scripts.push(new URL(r.url()).pathname)
	);
	await visitor.goto(`/u/${user.username}`, { waitUntil: 'networkidle' });
	expect(scripts.filter((s) => s.startsWith('/_app/'))).toEqual([]);
	expect(scripts).toContain('/public-enhance.js');
	const clock = visitor.locator('[data-hp-clock] time');
	const before = await clock.textContent();
	await visitor.clock.runFor(2 * 60 * 1000);
	await expect(clock).not.toHaveText(before ?? '');
	await ctx.close();
});
