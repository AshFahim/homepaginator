import { fail, redirect } from '@sveltejs/kit';
import { message, setError, superValidate } from 'sveltekit-superforms';
import { zod4 } from 'sveltekit-superforms/adapters';
import { deleteAccountSchema, passwordSchema, profileSchema } from '#lib/schemas/forms.ts';
import { api, ctxFrom } from '#lib/server/api.ts';
import { clearSessionCookie } from '#lib/server/session.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { User } from '#lib/types/api.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals }) => {
	const user = locals.user!;
	return {
		profile: await superValidate(
			{ display_name: user.display_name, username: user.username },
			zod4(profileSchema)
		),
		password: await superValidate(zod4(passwordSchema)),
		remove: await superValidate(zod4(deleteAccountSchema))
	};
};

export const actions: Actions = {
	profile: async (event) => {
		const form = await superValidate(event.request, zod4(profileSchema));
		if (!form.valid) return fail(400, { profile: form });
		try {
			await api<User>(ctxFrom(event), 'PATCH', '/users/me', form.data);
		} catch (err) {
			if (err instanceof ApiError && err.code === 'username_taken')
				return setError(form, 'username', 'This username is already taken.');
			if (err instanceof ApiError && err.status === 422) {
				for (const v of err.violations) {
					const f = v.path.replace(/^\//, '');
					if (f === 'username' || f === 'display_name') setError(form, f, v.message);
				}
				return fail(400, { profile: form });
			}
			throw err;
		}
		return message(form, 'Profile saved.');
	},
	avatar: async (event) => {
		const data = await event.request.formData();
		const assetId = data.get('asset_id');
		const body = { avatar_asset_id: typeof assetId === 'string' && assetId ? assetId : null };
		try {
			await api<User>(ctxFrom(event), 'PATCH', '/users/me', body);
		} catch (err) {
			if (err instanceof ApiError) return fail(400, { avatarError: err.message });
			throw err;
		}
		return { avatarSaved: true };
	},
	password: async (event) => {
		const form = await superValidate(event.request, zod4(passwordSchema));
		if (!form.valid) return fail(400, { password: form });
		try {
			await api(ctxFrom(event), 'POST', '/auth/password', {
				current_password: form.data.current_password,
				new_password: form.data.new_password
			});
		} catch (err) {
			if (err instanceof ApiError && err.status === 422) {
				const v = err.violations[0];
				if (v?.path === '/current_password') return setError(form, 'current_password', v.message);
				return setError(form, 'new_password', v?.message ?? 'Choose a different password.');
			}
			throw err;
		}
		form.data = { current_password: '', new_password: '', confirm: '' };
		return message(form, 'Password changed. Other devices were signed out.');
	},
	delete: async (event) => {
		const form = await superValidate(event.request, zod4(deleteAccountSchema));
		if (!form.valid) return fail(400, { remove: form });
		try {
			await api(ctxFrom(event), 'DELETE', '/users/me', { password: form.data.password });
		} catch (err) {
			if (err instanceof ApiError && err.status === 422)
				return setError(form, 'password', 'The password is incorrect.');
			throw err;
		}
		clearSessionCookie(event.cookies);
		redirect(303, '/?deleted=1');
	}
};
