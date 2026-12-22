import type { Cookies } from '@sveltejs/kit';
import { PUBLIC_APP_ORIGIN } from '$app/env/public';

/** `__Host-` cookies require HTTPS; plain-http local development uses a normal name. */
export const SECURE = PUBLIC_APP_ORIGIN.startsWith('https://');
export const SESSION_COOKIE = SECURE ? '__Host-hp_session' : 'hp_session';

export function setSessionCookie(cookies: Cookies, token: string, expiresAt: string) {
	cookies.set(SESSION_COOKIE, token, {
		path: '/',
		httpOnly: true,
		secure: SECURE,
		sameSite: 'lax',
		expires: new Date(expiresAt)
	});
}

export function clearSessionCookie(cookies: Cookies) {
	cookies.delete(SESSION_COOKIE, { path: '/', httpOnly: true, secure: SECURE, sameSite: 'lax' });
}
