import type { PageServerLoad } from './$types';
import { loadPublicHomepage } from '../../public-load.server.ts';

/** Static HTML: no framework JS is hydrated on public homepages (see public-enhance.js). */
export const csr = false;

export const load: PageServerLoad = (event) =>
	loadPublicHomepage(event, `/public/users/${event.params.username}`);
