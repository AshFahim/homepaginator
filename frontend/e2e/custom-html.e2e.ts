import { expect, test } from '@playwright/test';
import { createAndOpen, register, waitSaved } from './helpers.ts';

const PAYLOAD = `<p class="ok">Hello sandbox</p>
<script>alert('xss')</script>
<img src="x" onerror="alert(1)">
<img src="https://evil.example/pixel.gif">
<a href="javascript:alert(1)">bad link</a>
<form action="https://evil.example"><input name="pw"></form>
<iframe src="https://evil.example"></iframe>`;

test('custom HTML renders only inside the sandbox, without scripts or foreign requests', async ({
	page,
	browser
}) => {
	const user = await register(page);
	const id = await createAndOpen(page, 'Sandbox', false);
	const res = await page.request.get(`/api/homepages/${id}/configuration`);
	const { configuration, draft_revision } = await res.json();
	configuration.sections = [
		{
			id: 'w-html',
			type: 'widget',
			component: {
				id: 'html-1',
				type: 'custom_html',
				properties: {
					title: 'My block',
					height: 200,
					html: PAYLOAD,
					css: '.ok { color: rgb(255, 0, 0) } @import url(https://evil.example/x.css);'
				}
			}
		}
	];
	// CSS with @import is rejected server-side.
	const bad = await page.request.put(`/api/homepages/${id}/configuration`, {
		data: configuration,
		headers: { 'if-match': `"${draft_revision}"` }
	});
	expect(bad.status()).toBe(422);
	configuration.sections[0].component.properties.css = '.ok { color: rgb(255, 0, 0) }';
	const ok = await page.request.put(`/api/homepages/${id}/configuration`, {
		data: configuration,
		headers: { 'if-match': `"${draft_revision}"` }
	});
	expect(ok.status()).toBe(200);
	const stored = (await ok.json()).configuration.sections[0].component.properties.html as string;
	expect(stored).not.toMatch(/script|onerror|javascript:|<form|<iframe|evil\.example/);

	await page.request.patch(`/api/homepages/${id}`, { data: { visibility: 'public' } });
	await page.request.post(`/api/homepages/${id}/publish`, { data: {} });

	const visitor = await (await browser.newContext()).newPage();
	const dialogs: string[] = [];
	visitor.on('dialog', (d) => (dialogs.push(d.message()), d.dismiss()));
	const requests: string[] = [];
	visitor.on('request', (r) => requests.push(r.url()));
	await visitor.goto(`/u/${user.username}`);
	const frame = visitor.locator('iframe[title="My block"]');
	await expect(frame).toHaveAttribute('sandbox', 'allow-popups allow-popups-to-escape-sandbox');
	await expect(frame).toHaveAttribute('src', /^http:\/\/127\.0\.0\.1:8080\/sandbox\/v\//);
	await expect(frame.contentFrame().locator('p.ok')).toHaveText('Hello sandbox');
	await expect(frame.contentFrame().locator('p.ok')).toHaveCSS('color', 'rgb(255, 0, 0)');
	await expect(frame.contentFrame().locator('a')).toHaveCount(1);
	expect(dialogs).toEqual([]);
	expect(requests.filter((u) => u.includes('evil.example'))).toEqual([]);
	// The public page payload never contains the custom HTML source.
	expect(await visitor.content()).not.toContain('Hello sandbox');

	// Editor preview through a signed token.
	await page.reload();
	const editorFrame = page.locator('iframe[title="My block"]');
	await expect(editorFrame).toHaveAttribute('src', /\/sandbox\/preview\//);
	await expect(editorFrame.contentFrame().locator('p.ok')).toHaveText('Hello sandbox');
	await waitSaved(page);

	// The Monaco editor loads lazily under the app's CSP and applies edits.
	const errors: string[] = [];
	page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
	await page.locator('[data-node-id="html-1"]').click();
	await page.getByRole('button', { name: 'Edit HTML & CSS…' }).click();
	await expect(page.locator('.monaco-editor').first()).toBeVisible({ timeout: 20_000 });
	expect(errors.filter((e) => /Content Security Policy|worker/i.test(e))).toEqual([]);
	await page.getByRole('button', { name: 'Apply' }).click();
});
