import { api, ctxFrom } from '#lib/server/api.ts';
import { loadDraft } from '../editor-load.server.ts';
import type { PageServerLoad } from './$types';

/** Authenticated draft preview (never cached, never indexed). */
export const load: PageServerLoad = async (event) => {
	const draft = await loadDraft(event);
	let previewToken: string | undefined;
	try {
		previewToken = (
			await api<{ token: string }>(ctxFrom(event), 'POST', `/homepages/${event.params.id}/preview`)
		).token;
	} catch {
		previewToken = undefined;
	}
	event.setHeaders({ 'cache-control': 'private, no-store', 'x-robots-tag': 'noindex, nofollow' });
	return { ...draft, context: { ...draft.baseContext, previewToken, revision: draft.revision } };
};
