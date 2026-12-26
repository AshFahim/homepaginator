import { expect, type Page } from '@playwright/test';

export interface TestUser {
	username: string;
	email: string;
	password: string;
}

export function uniqueUser(prefix = 'e2e'): TestUser {
	const id = `${prefix}${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
	return { username: id, email: `${id}@example.test`, password: 'correct horse battery staple' };
}

export async function register(page: Page, user = uniqueUser()): Promise<TestUser> {
	await page.goto('/register');
	await page.getByLabel('Display name').fill('E2E Tester');
	await page.getByLabel('Username').fill(user.username);
	await page.getByLabel('Email').fill(user.email);
	await page.getByLabel('Password').fill(user.password);
	await page.getByRole('button', { name: 'Create account' }).click();
	await page.waitForURL('**/dashboard**');
	await page.waitForLoadState('networkidle');
	return user;
}

/** Creates a homepage through the BFF API (session cookie) and opens it in the editor. */
export async function createAndOpen(
	page: Page,
	name = 'E2E Home',
	starter = true
): Promise<string> {
	const res = await page.request.post('/api/homepages', { data: { name, starter } });
	expect(res.status()).toBe(201);
	const { id } = (await res.json()) as { id: string };
	await page.goto(`/editor/${id}`);
	await expect(page.locator('.hp-root')).toBeVisible();
	await page.waitForLoadState('networkidle');
	return id;
}

export async function savedConfig(page: Page, id: string) {
	const res = await page.request.get(`/api/homepages/${id}/configuration`);
	expect(res.ok()).toBe(true);
	return (await res.json()) as {
		configuration: {
			sections: {
				id: string;
				type: string;
				components?: { id: string; properties: { title?: string; url?: string } }[];
			}[];
			metadata: { name: string };
		};
		draft_revision: number;
	};
}

export async function waitSaved(page: Page) {
	await expect(page.getByRole('status').filter({ hasText: /^\s*Saved\s*$/ })).toBeVisible({
		timeout: 15_000
	});
}

/** Pointer drag in small steps (DnD libraries ignore single-jump synthetic drags). */
export async function drag(
	page: Page,
	from: { x: number; y: number },
	to: { x: number; y: number }
) {
	await page.mouse.move(from.x, from.y);
	await page.mouse.down();
	await page.mouse.move(from.x + 5, from.y + 5, { steps: 5 });
	await page.mouse.move(to.x, to.y, { steps: 20 });
	await page.mouse.move(to.x + 2, to.y + 2, { steps: 5 });
	await page.mouse.up();
}

/** Navigates and waits until the page is hydrated (no pending requests). */
export async function gotoReady(page: Page, path: string) {
	await page.goto(path);
	await page.waitForLoadState('networkidle');
}
