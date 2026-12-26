import { error } from '@sveltejs/kit';
import { PUBLIC_ASSET_ORIGIN, PUBLIC_SANDBOX_ORIGIN } from '$app/env/public';
import { api, ctxFrom } from '#lib/server/api.ts';
import { ApiError } from '#lib/api/errors.ts';
import { homepageConfig } from '#lib/schemas/config.ts';
import type { ConfigurationResponse, Homepage } from '#lib/types/api.ts';

export async function loadDraft(event: Parameters<typeof ctxFrom>[0] & { params: { id: string } }) {
	const ctx = ctxFrom(event);
	try {
		const [homepage, cfg] = await Promise.all([
			api<Homepage>(ctx, 'GET', `/homepages/${event.params.id}`),
			api<ConfigurationResponse>(ctx, 'GET', `/homepages/${event.params.id}/configuration`)
		]);
		const parsed = homepageConfig.safeParse(cfg.configuration);
		if (!parsed.success) error(500, 'This homepage could not be opened in the editor.');
		return {
			homepage,
			config: parsed.data,
			revision: cfg.draft_revision,
			baseContext: {
				mode: 'editor' as const,
				assetOrigin: PUBLIC_ASSET_ORIGIN,
				sandboxOrigin: PUBLIC_SANDBOX_ORIGIN,
				apiBase: '/api',
				now: Date.now()
			}
		};
	} catch (err) {
		if (err instanceof ApiError && err.status === 404) error(404, 'Homepage not found.');
		throw err;
	}
}
