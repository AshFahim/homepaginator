import { api, ctxFrom } from '#lib/server/api.ts';
import type { HomepageList } from '#lib/types/api.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:homepages');
	const list = await api<HomepageList>(ctxFrom(event), 'GET', '/homepages?limit=6');
	return { recent: list.items, counts: list.counts };
};
