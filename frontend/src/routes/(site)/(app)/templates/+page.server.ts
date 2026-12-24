import { PUBLIC_ASSET_ORIGIN, PUBLIC_SANDBOX_ORIGIN } from '$app/env/public';
import { api, ctxFrom } from '#lib/server/api.ts';
import { homepageConfig } from '#lib/schemas/config.ts';
import type { Template } from '#lib/types/api.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const res = await api<{ items: Template[]; categories: string[] }>(
		ctxFrom(event),
		'GET',
		'/templates'
	);
	const templates = res.items.flatMap((t) => {
		const parsed = homepageConfig.safeParse(t.configuration);
		return parsed.success ? [{ ...t, configuration: parsed.data }] : [];
	});
	return {
		templates,
		categories: res.categories,
		context: {
			mode: 'editor' as const,
			assetOrigin: PUBLIC_ASSET_ORIGIN,
			sandboxOrigin: PUBLIC_SANDBOX_ORIGIN,
			apiBase: '/api',
			now: Date.now()
		}
	};
};
