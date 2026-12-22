import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';
import { playwright } from '@vitest/browser-playwright';
import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';

/**
 * Placeholders replaced at runtime in hooks.server.ts with the configured origins, so one
 * build works in every environment.
 */
export const CSP_SANDBOX_PLACEHOLDER = 'https://sandbox-origin.placeholder.invalid';
export const CSP_ASSET_PLACEHOLDER = 'https://asset-origin.placeholder.invalid';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter(),
			// The single repository-root .env is shared by backend and frontend in development.
			env: { dir: '..' },
			csp: {
				mode: 'auto',
				directives: {
					'default-src': ['self'],
					'script-src': ['self'],
					// Svelte SSR emits style attributes; user CSS never runs on this origin.
					'style-src': ['self', 'unsafe-inline'],
					'img-src': ['self', 'data:', CSP_ASSET_PLACEHOLDER],
					'font-src': ['self', 'data:'],
					'connect-src': ['self'],
					'frame-src': [CSP_SANDBOX_PLACEHOLDER],
					// Monaco editor workers (editor route only loads them).
					'worker-src': ['self', 'blob:'],
					'form-action': [
						'self',
						'https://www.google.com',
						'https://www.bing.com',
						'https://duckduckgo.com',
						'https://search.brave.com'
					],
					'frame-ancestors': ['none'],
					'base-uri': ['none'],
					'object-src': ['none']
				}
			}
		})
	],
	test: {
		expect: { requireAssertions: true },
		projects: [
			{
				extends: './vite.config.ts',
				test: {
					name: 'client',
					browser: {
						enabled: true,
						provider: playwright(),
						instances: [{ browser: 'chromium', headless: true }]
					},
					include: ['src/**/*.svelte.{test,spec}.{js,ts}'],
					exclude: ['src/lib/server/**']
				}
			},
			{
				extends: './vite.config.ts',
				test: {
					name: 'server',
					environment: 'node',
					include: ['src/**/*.{test,spec}.{js,ts}'],
					exclude: ['src/**/*.svelte.{test,spec}.{js,ts}']
				}
			}
		]
	}
});
