import { expect, test } from '@playwright/test';
import { createAndOpen, register, waitSaved } from './helpers.ts';

/** 64×40 solid PNG generated in-browser so the test needs no fixture files. */
async function pngBuffer(page: import('@playwright/test').Page): Promise<Buffer> {
	const data = await page.evaluate(() => {
		const c = document.createElement('canvas');
		c.width = 64;
		c.height = 40;
		const g = c.getContext('2d')!;
		g.fillStyle = '#3366ff';
		g.fillRect(0, 0, 64, 40);
		return c.toDataURL('image/png').split(',')[1];
	});
	return Buffer.from(data, 'base64');
}

test('upload a background image, publish, and visitors see it from the asset origin', async ({
	page,
	browser
}) => {
	const user = await register(page);
	const id = await createAndOpen(page, 'Image page');
	await page.getByRole('button', { name: 'Page', exact: true }).click();
	await page.getByRole('radio', { name: 'Image' }).click();
	await expect(page.getByRole('dialog', { name: 'Choose a background image' })).toBeVisible();
	await page
		.locator('input[type=file]')
		.setInputFiles({ name: 'bg.png', mimeType: 'image/png', buffer: await pngBuffer(page) });
	await expect(page.locator('.ed-viewport img.hp-bg-image')).toHaveAttribute(
		'src',
		/^http:\/\/127\.0\.0\.1:8080\/assets\/[0-9a-f-]{36}/
	);
	await waitSaved(page);

	// Rejects non-images.
	await page.getByRole('button', { name: 'Change background image' }).click();
	await page.locator('input[type=file]').setInputFiles({
		name: 'evil.svg',
		mimeType: 'image/svg+xml',
		buffer: Buffer.from('<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>')
	});
	await expect(page.getByText('This file type is not supported.')).toBeVisible();
	await page.keyboard.press('Escape');

	await page.request.patch(`/api/homepages/${id}`, { data: { visibility: 'public' } });
	await page.request.post(`/api/homepages/${id}/publish`, { data: {} });
	const visitor = await (await browser.newContext()).newPage();
	await visitor.goto(`/u/${user.username}`);
	const img = visitor.locator('img.hp-bg-image');
	await expect(img).toHaveAttribute('fetchpriority', 'high');
	await expect
		.poll(() => img.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth))
		.toBeGreaterThan(0);
});
