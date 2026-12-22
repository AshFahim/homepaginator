import { redirect, type RequestHandler } from '@sveltejs/kit';
import { api, ctxFrom } from '#lib/server/api.ts';
import { clearSessionCookie } from '#lib/server/session.ts';

/** POST only (SvelteKit's origin check protects it). Revokes the server-side session. */
export const POST: RequestHandler = async (event) => {
	if (event.locals.sessionToken) {
		try {
			await api(ctxFrom(event), 'POST', '/auth/logout');
		} catch {
			// The cookie is cleared regardless; an unreachable API must not keep users signed in locally.
		}
	}
	clearSessionCookie(event.cookies);
	redirect(303, '/login');
};
