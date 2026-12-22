import type { Handle, HandleServerError } from '@sveltejs/kit/hooks';
import { sequence } from '@sveltejs/kit/hooks';
import { PUBLIC_ASSET_ORIGIN, PUBLIC_SANDBOX_ORIGIN } from '$app/env/public';
import { api, ctxFrom } from '#lib/server/api.ts';
import { SESSION_COOKIE, clearSessionCookie } from '#lib/server/session.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { User } from '#lib/types/api.ts';

const SANDBOX_PLACEHOLDER = 'https://sandbox-origin.placeholder.invalid';
const ASSET_PLACEHOLDER = 'https://asset-origin.placeholder.invalid';

const requestId: Handle = ({ event, resolve }) => {
	event.locals.requestId = crypto.randomUUID();
	return resolve(event);
};

/** Resolves the session cookie to a user via the Rust API (the authority). */
const session: Handle = async ({ event, resolve }) => {
	event.locals.user = null;
	event.locals.sessionToken = null;
	const token = event.cookies.get(SESSION_COOKIE) ?? null;
	const needsUser = !event.url.pathname.startsWith('/u/') && !event.url.pathname.startsWith('/p/');
	if (token && needsUser) {
		event.locals.sessionToken = token;
		try {
			event.locals.user = await api<User>(ctxFrom(event), 'GET', '/auth/me');
		} catch (err) {
			if (err instanceof ApiError && err.status === 401) {
				clearSessionCookie(event.cookies);
				event.locals.sessionToken = null;
			} else {
				throw err;
			}
		}
	}
	return resolve(event);
};

const securityHeaders: Handle = async ({ event, resolve }) => {
	const response = await resolve(event);
	const h = response.headers;
	const csp = h.get('content-security-policy');
	if (csp) {
		h.set(
			'content-security-policy',
			csp
				.replaceAll(SANDBOX_PLACEHOLDER, PUBLIC_SANDBOX_ORIGIN)
				.replaceAll(ASSET_PLACEHOLDER, PUBLIC_ASSET_ORIGIN)
		);
	}
	h.set('x-content-type-options', 'nosniff');
	h.set('referrer-policy', 'strict-origin-when-cross-origin');
	h.set('permissions-policy', 'camera=(), microphone=(), geolocation=(), payment=(), usb=()');
	h.set('cross-origin-opener-policy', 'same-origin');
	if (!h.has('cache-control') && event.locals.user) h.set('cache-control', 'private, no-store');
	return response;
};

/** Conditional GET for public homepages: matching ETag → 304 with no body. */
const conditionalGet: Handle = async ({ event, resolve }) => {
	const response = await resolve(event);
	const etag = response.headers.get('etag');
	const inm = event.request.headers.get('if-none-match');
	if (
		event.request.method === 'GET' &&
		etag &&
		inm &&
		inm.split(',').some((t) => t.trim() === etag)
	) {
		return new Response(null, { status: 304, headers: response.headers });
	}
	return response;
};

export const handle = sequence(requestId, session, securityHeaders, conditionalGet);

export const handleError: HandleServerError = ({ kind, error, event }) => {
	const requestId = event.locals.requestId;
	if (kind !== 'unknown') return { requestId };
	if (error instanceof ApiError && error.status === 0) {
		return {
			status: 503,
			message: 'The service is temporarily unavailable. Please try again.',
			requestId
		};
	}
	console.error(`[${requestId}]`, error);
	return { status: 500, message: 'Something went wrong on our side.', requestId };
};
