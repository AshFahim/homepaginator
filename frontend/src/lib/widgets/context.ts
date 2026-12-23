import { getContext, setContext } from 'svelte';

/** Environment for widgets. Set once by HomepageRenderer; never contains secrets. */
export interface RenderContext {
	mode: 'public' | 'editor';
	assetOrigin: string;
	sandboxOrigin: string;
	/** Same-origin base for browser API calls (weather), e.g. `/api`. */
	apiBase: string;
	/** Published version id: custom HTML is served from /sandbox/v/{version}/{component}. */
	versionId?: string;
	/** Editor preview: /sandbox/preview/{token}/{component}?r={revision}. */
	previewToken?: string;
	revision?: number;
	/** Server render time (ms) so SSR and hydration agree on clock/date output. */
	now: number;
}

const KEY = Symbol('homepage-render-context');

export function setRenderContext(ctx: () => RenderContext) {
	setContext(KEY, ctx);
}

/**
 * Returns a getter (call during component init). Widgets read it through `$derived`, so
 * later changes (editor preview token, revision) propagate.
 */
export function useRenderContext(): () => RenderContext {
	const get = getContext<(() => RenderContext) | undefined>(KEY);
	if (!get) throw new Error('RenderContext missing: render widgets inside HomepageRenderer');
	return get;
}

export function assetUrl(ctx: RenderContext, id: string, width?: number): string {
	return width ? `${ctx.assetOrigin}/assets/${id}/w/${width}` : `${ctx.assetOrigin}/assets/${id}`;
}

/** Only http(s) links ever reach an href (defence in depth; the backend already validated). */
export function safeHref(url: string): string | undefined {
	try {
		const u = new URL(url);
		return u.protocol === 'http:' || u.protocol === 'https:' ? u.href : undefined;
	} catch {
		return undefined;
	}
}
