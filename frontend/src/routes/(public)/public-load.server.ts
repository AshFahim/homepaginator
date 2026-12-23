import { error } from '@sveltejs/kit';
import { version } from '$app/env';
import { PUBLIC_ASSET_ORIGIN, PUBLIC_SANDBOX_ORIGIN } from '$app/env/public';
import { apiRequest } from '#lib/server/api.ts';
import { toApiError } from '#lib/api/errors.ts';
import { homepageConfig } from '#lib/schemas/config.ts';
import type { PublicHomepage } from '#lib/types/api.ts';

/** Shared server load for /u/{username} and /p/{slug}. */
export async function loadPublicHomepage(
	event: {
		fetch: typeof fetch;
		setHeaders: (h: Record<string, string>) => void;
		locals: App.Locals;
		url: URL;
		getClientAddress: () => string;
	},
	apiPath: string
) {
	const res = await apiRequest(
		{
			fetch: event.fetch,
			token: null,
			requestId: event.locals.requestId,
			clientAddress: event.getClientAddress()
		},
		'GET',
		apiPath
	);
	if (res.status === 404) error(404, 'This homepage does not exist or is not published.');
	if (!res.ok) throw await toApiError(res);
	const homepage = (await res.json()) as PublicHomepage;
	const parsed = homepageConfig.safeParse(homepage.configuration);
	if (!parsed.success) error(500, 'This homepage could not be displayed.');

	const headers: Record<string, string> = {
		// Revalidate every time (cheap 304s); republishing is visible immediately.
		'cache-control': 'public, max-age=0, must-revalidate',
		etag: `"${homepage.version_id}-${version}"`
	};
	if (!homepage.indexable) headers['x-robots-tag'] = 'noindex, nofollow';
	event.setHeaders(headers);

	return {
		homepage: { ...homepage, configuration: parsed.data },
		context: {
			mode: 'public' as const,
			assetOrigin: PUBLIC_ASSET_ORIGIN,
			sandboxOrigin: PUBLIC_SANDBOX_ORIGIN,
			apiBase: '/api',
			versionId: homepage.version_id,
			now: Date.now()
		},
		canonical: event.url.origin + event.url.pathname
	};
}
