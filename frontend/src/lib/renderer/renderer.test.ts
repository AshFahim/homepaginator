import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import HomepageRenderer from './HomepageRenderer.svelte';
import { homepageConfig } from '#lib/schemas/config.ts';
import type { RenderContext } from '#lib/widgets/context.ts';

const FIXTURES = join(import.meta.dirname, '../../../../shared/schemas/fixtures/valid');
const context: RenderContext = {
	mode: 'public',
	assetOrigin: 'https://assets.example',
	sandboxOrigin: 'https://sandbox.example',
	apiBase: '/api',
	versionId: '01a2b780-0000-7000-8000-000000000000',
	now: Date.UTC(2027, 0, 1, 9, 41)
};

describe('public renderer (SSR)', () => {
	const files = readdirSync(FIXTURES).filter((f) => f.endsWith('.json'));
	it.each(files)('renders valid/%s without client JS', (file) => {
		const config = homepageConfig.parse(JSON.parse(readFileSync(join(FIXTURES, file), 'utf8')));
		const { body } = render(HomepageRenderer, { props: { config, context } });
		expect(body).toContain(`<h1 class="hp-sr-only`);
		expect(body).toContain(config.metadata.name.replace(/&/g, '&amp;'));
		// Every shortcut is a real link with an http(s) href.
		for (const href of body.matchAll(/class="hp-shortcut[^"]*"[^>]*href="([^"]+)"/g)) {
			expect(href[1]).toMatch(/^https?:\/\//);
		}
		// Custom HTML only ever appears as a sandboxed iframe to the sandbox origin.
		expect(body).not.toContain('srcdoc');
		for (const frame of body.matchAll(/<iframe[^>]*>/g)) {
			expect(frame[0]).toContain('sandbox="allow-popups allow-popups-to-escape-sandbox"');
			expect(frame[0]).toContain('src="https://sandbox.example/sandbox/v/');
		}
	});

	it('renders the clock from the server timestamp and search as a plain GET form', () => {
		const config = homepageConfig.parse(
			JSON.parse(readFileSync(join(FIXTURES, 'all-components.json'), 'utf8'))
		);
		const { body } = render(HomepageRenderer, { props: { config, context } });
		expect(body).toMatch(
			/<time datetime="2027-01-01T09:41:00.000Z">\d\d:\d\d:\d\d (am|pm)<\/time>/i
		);
		expect(body).toContain('action="https://search.brave.com/search"');
		expect(body).toContain('method="GET"');
		expect(body).toContain('data-hp-weather');
	});

	it('ignores unsafe values smuggled into style-relevant fields', () => {
		const config = homepageConfig.parse(
			JSON.parse(readFileSync(join(FIXTURES, 'minimal.json'), 'utf8'))
		);
		const evil = {
			...config,
			theme: { ...config.theme, accent: 'red;background:url(https://evil)' }
		};
		const { body } = render(HomepageRenderer, { props: { config: evil, context } });
		expect(body).not.toContain('evil');
	});
});
