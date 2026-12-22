import { fail, redirect } from '@sveltejs/kit';
import { superValidate, setError } from 'sveltekit-superforms';
import { zod4 } from 'sveltekit-superforms/adapters';
import { loginSchema } from '#lib/schemas/forms.ts';
import { api, ctxFrom } from '#lib/server/api.ts';
import { setSessionCookie } from '#lib/server/session.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { SessionResponse } from '#lib/types/api.ts';
import type { Actions, PageServerLoad } from './$types';

function safeRedirect(target: string | null): string {
	return target && target.startsWith('/') && !target.startsWith('//') ? target : '/dashboard';
}

export const load: PageServerLoad = async ({ locals, url }) => {
	if (locals.user) redirect(303, safeRedirect(url.searchParams.get('redirectTo')));
	return { form: await superValidate(zod4(loginSchema)) };
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate(event.request, zod4(loginSchema));
		if (!form.valid) return fail(400, { form });
		try {
			const session = await api<SessionResponse>(
				{ ...ctxFrom(event), token: null },
				'POST',
				'/auth/login',
				form.data
			);
			setSessionCookie(event.cookies, session.token, session.expires_at);
		} catch (err) {
			if (err instanceof ApiError && err.status === 401)
				return setError(form, 'password', 'Incorrect email or password.');
			if (err instanceof ApiError && err.status === 429)
				return setError(form, '', 'Too many attempts. Wait a minute and try again.');
			if (err instanceof ApiError)
				return setError(form, '', 'Sign-in is unavailable right now. Please try again.');
			throw err;
		}
		redirect(303, safeRedirect(event.url.searchParams.get('redirectTo')));
	}
};
