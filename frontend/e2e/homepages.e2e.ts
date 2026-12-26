import { expect, test } from '@playwright/test';
import { gotoReady, register } from './helpers.ts';

test('create, rename, duplicate and delete homepages from the dashboard', async ({ page }) => {
	await register(page);
	await expect(page.getByText('Create your first homepage')).toBeVisible();
	await page.getByRole('button', { name: 'New homepage' }).first().click();
	await page.getByLabel('Name').fill('Work start page');
	await page.getByRole('button', { name: 'Create and edit' }).click();
	await page.waitForURL('**/editor/**');

	await gotoReady(page, '/homepages');
	const card = page.getByRole('article').filter({ hasText: 'Work start page' });
	await expect(card).toBeVisible();
	await card.getByRole('button', { name: /More actions/ }).click();
	await page.getByRole('menuitem', { name: 'Settings & visibility' }).click();
	await page.getByLabel('Name').fill('Renamed page');
	await page.getByRole('button', { name: 'Save' }).click();
	await expect(page.getByRole('article').filter({ hasText: 'Renamed page' })).toBeVisible();

	await page
		.getByRole('article')
		.filter({ hasText: 'Renamed page' })
		.getByRole('button', { name: /More actions/ })
		.click();
	await page.getByRole('menuitem', { name: 'Duplicate' }).click();
	await expect(page.getByRole('article').filter({ hasText: 'Renamed page (copy)' })).toBeVisible();

	await page
		.getByRole('article')
		.filter({ hasText: 'Renamed page (copy)' })
		.getByRole('button', { name: /More actions/ })
		.click();
	await page.getByRole('menuitem', { name: 'Delete' }).click();
	await page.getByRole('button', { name: 'Delete homepage' }).click();
	await expect(page.getByRole('article').filter({ hasText: 'Renamed page (copy)' })).toHaveCount(0);
	await expect(page.getByRole('article')).toHaveCount(1);
});

test('templates create homepages', async ({ page }) => {
	await register(page);
	await gotoReady(page, '/templates');
	await page.getByRole('button', { name: 'Developer', exact: true }).click();
	await page
		.getByRole('article')
		.filter({ hasText: 'Developer Hub' })
		.getByRole('button', { name: 'Use template' })
		.click();
	await page.waitForURL('**/editor/**');
	await expect(page.locator('.hp-root')).toContainText('Rust docs');
});
