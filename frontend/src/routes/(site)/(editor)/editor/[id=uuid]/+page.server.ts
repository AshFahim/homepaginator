import type { PageServerLoad } from './$types';
import { loadDraft } from './editor-load.server.ts';

export const load: PageServerLoad = (event) => loadDraft(event);
