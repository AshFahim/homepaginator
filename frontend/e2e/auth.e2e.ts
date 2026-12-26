import { expect, test } from '@playwright/test';
import { register, uniqueUser } from './helpers.ts';

test('register, logout, wrong password, login, protected routes', async ({ page }) => {
	await page.goto('/dashboard');
	await expect(page).toHaveURL(/\/login\?redirectTo=%2Fdashboard/);

	const user = await register(page);
	await expect(page.getByRole('heading', { name: /Welcome|Hi/ })).toBeVisible();

	await page.getByRole('button', { name: 'Account menu' }).first().click();
	await page.getByRole('menuitem', { name: 'Sign out' }).click();
	await page.waitForURL('**/login');

	await page.getByLabel('Email').fill(user.email);
	await page.getByLabel('Password').fill('definitely wrong password');
	await page.getByRole('button', { name: 'Sign in' }).click();
	await expect(page.getByText('Incorrect email or password.')).toBeVisible();

	await page.getByLabel('Password').fill(user.password);
	await page.getByRole('button', { name: 'Sign in' }).click();
	await page.waitForURL('**/dashboard');
	const cookies = await page.context().cookies();
	const session = cookies.find((c) => c.name.endsWith('hp_session'));
	expect(session?.httpOnly).toBe(true);
	expect(session?.sameSite).toBe('Lax');
	// The token is never exposed to page scripts.
	expect(await page.evaluate(() => document.cookie)).not.toContain('hp_session');
});

test('registration validation and duplicate usernames', async ({ page, browser }) => {
	const user = await register(page);
	const other = await browser.newPage();
	await other.goto('/register');
	await other.waitForLoadState('networkidle');
	await other.getByLabel('Display name').fill('Dup');
	await other.getByLabel('Username').fill(user.username);
	await other.getByLabel('Email').fill(uniqueUser().email);
	await other.getByLabel('Password').fill('short');
	await other.getByRole('button', { name: 'Create account' }).click();
	await expect(other.getByText('Use at least 10 characters.')).toBeVisible();
	await other.getByLabel('Password').fill('long enough password');
	await other.getByRole('button', { name: 'Create account' }).click();
	await expect(other.getByText('This username is already taken.')).toBeVisible();
	await other.close();
});
