import { fail, redirect } from '@sveltejs/kit';
import { superValidate, setError } from 'sveltekit-superforms';
import { zod4 } from 'sveltekit-superforms/adapters';
import { registerSchema } from '#lib/schemas/forms.ts';
import { api, ctxFrom } from '#lib/server/api.ts';
import { setSessionCookie } from '#lib/server/session.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { SessionResponse } from '#lib/types/api.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals }) => {
	if (locals.user) redirect(303, '/dashboard');
	return { form: await superValidate(zod4(registerSchema)) };
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate(event.request, zod4(registerSchema));
		if (!form.valid) return fail(400, { form });
		try {
			const session = await api<SessionResponse>(
				{ ...ctxFrom(event), token: null },
				'POST',
				'/auth/register',
				form.data
			);
			setSessionCookie(event.cookies, session.token, session.expires_at);
		} catch (err) {
			if (err instanceof ApiError) {
				if (err.code === 'email_taken')
					return setError(form, 'email', 'An account with this email already exists.');
				if (err.code === 'username_taken')
					return setError(form, 'username', 'This username is already taken.');
				if (err.code === 'validation_failed') {
					for (const v of err.violations) {
						const field = v.path.replace(/^\//, '') as
							'email' | 'username' | 'password' | 'display_name';
						if (['email', 'username', 'password', 'display_name'].includes(field))
							setError(form, field, v.message);
					}
					return fail(400, { form });
				}
				if (err.status === 429)
					return setError(form, '', 'Too many attempts. Wait a minute and try again.');
				return setError(form, '', 'Registration is unavailable right now. Please try again.');
			}
			throw err;
		}
		redirect(303, '/dashboard?welcome=1');
	}
};
