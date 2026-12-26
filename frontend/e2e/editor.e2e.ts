import { expect, test } from '@playwright/test';
import { createAndOpen, drag, register, savedConfig, waitSaved } from './helpers.ts';

test.beforeEach(async ({ page }) => {
	await register(page);
});

test('add a shortcut, edit it, reject an invalid URL, autosave', async ({ page }) => {
	const id = await createAndOpen(page);
	await page
		.locator('[data-node-id]')
		.filter({ hasText: 'Favorites' })
		.first()
		.click({ position: { x: 10, y: 8 } });
	await page.getByRole('button', { name: 'Add Shortcut', exact: true }).click();
	await expect(page.getByLabel('Title')).toHaveValue('New link');
	await page.getByLabel('Title').fill('Rust');
	await page.getByLabel('URL').fill('javascript:alert(1)');
	await page.getByLabel('URL').blur();
	await expect(page.getByText('Only http and https links are allowed.')).toBeVisible();
	await page.getByLabel('URL').fill('www.rust-lang.org');
	await page.getByLabel('URL').press('Enter');
	await expect(page.getByText('Opens www.rust-lang.org')).toBeVisible();
	await waitSaved(page);
	const saved = await savedConfig(page, id);
	const group = saved.configuration.sections.find((s) => s.type === 'shortcut_group');
	const rust = group?.components?.find((c) => c.properties.title === 'Rust');
	expect(rust?.properties.url).toBe('https://www.rust-lang.org/');
	await page.reload();
	await expect(page.locator('.hp-root')).toContainText('Rust');
});

test('drag-and-drop reorders shortcuts and persists; undo/redo; keyboard move', async ({
	page
}) => {
	const id = await createAndOpen(page);
	const titles = async () => {
		const cfg = await savedConfig(page, id);
		return cfg.configuration.sections
			.find((s) => s.type === 'shortcut_group')
			?.components?.map((c) => c.properties.title);
	};
	expect(await titles()).toEqual(['GitHub', 'Mail', 'Calendar', 'News']);

	const github = await page.locator('[data-node-id="shortcut-github"]').boundingBox();
	const calendar = await page.locator('[data-node-id="shortcut-calendar"]').boundingBox();
	if (!github || !calendar) throw new Error('missing nodes');
	await drag(
		page,
		{ x: github.x + github.width / 2, y: github.y + github.height / 2 },
		{ x: calendar.x + calendar.width * 0.75, y: calendar.y + calendar.height / 2 }
	);
	await waitSaved(page);
	await expect.poll(titles).not.toEqual(['GitHub', 'Mail', 'Calendar', 'News']);
	const afterDrag = await titles();
	expect(afterDrag?.[0]).toBe('Mail');
	expect(afterDrag).toHaveLength(4);

	await page.keyboard.press('Control+z');
	await waitSaved(page);
	await expect.poll(titles).toEqual(['GitHub', 'Mail', 'Calendar', 'News']);
	await page.keyboard.press('Control+Shift+z');
	await waitSaved(page);
	await expect.poll(titles).toEqual(afterDrag);

	// Keyboard-only reorder with Alt+ArrowDown on the selected shortcut.
	await page.locator('[data-node-id="shortcut-news"]').click();
	await page.keyboard.press('Alt+ArrowUp');
	await waitSaved(page);
	const kb = await titles();
	expect(kb?.indexOf('News')).toBe(2);

	await page.reload();
	await expect(page.locator('.hp-root')).toBeVisible();
	expect(await titles()).toEqual(kb);
});

test('insert widgets, delete, viewport switcher and preview mode', async ({ page }) => {
	const id = await createAndOpen(page, 'Widgets', false);
	await expect(page.locator('[data-zone="page"].is-empty')).toBeVisible();
	await page.getByRole('button', { name: 'Add Date' }).click();
	await page.getByRole('button', { name: 'Add Text' }).click();
	await page.getByRole('button', { name: 'Add Content section' }).click();
	await waitSaved(page);
	let cfg = await savedConfig(page, id);
	expect(cfg.configuration.sections.map((s) => s.type)).toEqual(['widget', 'widget', 'content']);

	await page.getByRole('radio', { name: 'Mobile' }).click();
	await expect(page.locator('.ed-viewport.mobile')).toBeVisible();
	await page.getByRole('radio', { name: 'Desktop' }).click();

	await page.locator('[data-node-id]').filter({ hasText: 'Write something here.' }).last().click();
	await page.keyboard.press('Delete');
	await waitSaved(page);
	cfg = await savedConfig(page, id);
	expect(cfg.configuration.sections).toHaveLength(2);

	await page.getByRole('button', { name: 'Preview' }).click();
	await expect(page.locator('.ed-frame')).toHaveCount(0);
	await page.getByRole('button', { name: 'Edit' }).click();
	await expect(page.locator('.ed-frame').first()).toBeVisible();
});

test('theme changes apply to the canvas and persist', async ({ page }) => {
	const id = await createAndOpen(page);
	await page.getByRole('button', { name: 'Page', exact: true }).click();
	await page.getByRole('radio', { name: 'Color' }).click();
	await page.locator('#ps-bgc').fill('#f5f5f0');
	await page.getByLabel('Mode').selectOption('light');
	await expect(page.locator('.hp-root')).toHaveCSS('background-color', 'rgb(245, 245, 240)');
	// The default accent is too light for a near-white background: the editor warns.
	await expect(page.getByText(/Accent contrast is/)).toBeVisible();
	await page.locator('#ps-accent').fill('#2f4fd0');
	await expect(page.getByText(/contrast is/)).toHaveCount(0);
	await page.locator('#ps-text').fill('#eeeeee');
	await expect(page.getByText(/Text contrast is/)).toBeVisible();
	await waitSaved(page);
	const cfg = await savedConfig(page, id);
	expect(cfg.configuration).toMatchObject({
		theme: { mode: 'light', background: { type: 'solid', value: '#f5f5f0' } }
	});
});
