/**
 * BFF proxy: browser → SvelteKit (same origin, session cookie) → Rust API (bearer token).
 * Only allowlisted paths/methods are forwarded; client Authorization/Cookie headers are
 * never passed through. The browser never learns the API origin or the session token.
 */
import { error, type RequestHandler } from '@sveltejs/kit';
import { API_INTERNAL_URL } from '$app/env/private';

const RULES: { pattern: RegExp; methods: string[]; auth: boolean }[] = [
	{
		pattern:
			/^homepages(\/[0-9a-f-]{36}(\/(configuration|preview|publish|unpublish|duplicate|versions(\/[0-9a-f-]{36}(\/restore)?)?))?)?$/,
		methods: ['GET', 'POST', 'PUT', 'PATCH', 'DELETE'],
		auth: true
	},
	{ pattern: /^homepages\/from-template\/[0-9a-f-]{36}$/, methods: ['POST'], auth: true },
	{
		pattern: /^assets(\/upload|\/favicon|\/[0-9a-f-]{36})?$/,
		methods: ['GET', 'POST', 'DELETE'],
		auth: true
	},
	{
		pattern: /^users\/me\/preferences(\/[a-z][a-z0-9_.]{0,63})?$/,
		methods: ['GET', 'PUT'],
		auth: true
	},
	{ pattern: /^templates(\/[0-9a-f-]{36})?$/, methods: ['GET'], auth: false },
	{ pattern: /^public\/weather$/, methods: ['GET'], auth: false }
];

const FORWARD_REQUEST_HEADERS = ['content-type', 'if-match', 'if-none-match', 'accept'];
const FORWARD_RESPONSE_HEADERS = [
	'content-type',
	'etag',
	'cache-control',
	'retry-after',
	'x-request-id'
];

const proxy: RequestHandler = async ({ request, params, url, locals, fetch, getClientAddress }) => {
	const path = params.path ?? '';
	const rule = RULES.find((r) => r.pattern.test(path));
	if (!rule || !rule.methods.includes(request.method)) error(404, 'Not found');
	if (request.method !== 'GET') {
		const origin = request.headers.get('origin');
		if (origin && origin !== url.origin) error(403, 'Cross-origin request blocked');
	}
	if (rule.auth && !locals.sessionToken) {
		return Response.json(
			{
				error: {
					code: 'unauthenticated',
					message: 'Your session has expired. Please sign in again.',
					request_id: locals.requestId
				}
			},
			{ status: 401 }
		);
	}
	const headers = new Headers();
	for (const h of FORWARD_REQUEST_HEADERS) {
		const v = request.headers.get(h);
		if (v) headers.set(h, v);
	}
	if (rule.auth && locals.sessionToken)
		headers.set('authorization', `Bearer ${locals.sessionToken}`);
	headers.set('x-request-id', locals.requestId);
	headers.set('x-forwarded-for', getClientAddress());
	const hasBody = !['GET', 'HEAD'].includes(request.method);
	let upstream: Response;
	try {
		upstream = await fetch(`${API_INTERNAL_URL}/api/v1/${path}${url.search}`, {
			method: request.method,
			headers,
			body: hasBody ? await request.arrayBuffer() : undefined
		});
	} catch {
		return Response.json(
			{
				error: {
					code: 'network_error',
					message: 'The service is temporarily unavailable.',
					request_id: locals.requestId
				}
			},
			{ status: 503 }
		);
	}
	const out = new Headers();
	for (const h of FORWARD_RESPONSE_HEADERS) {
		const v = upstream.headers.get(h);
		if (v) out.set(h, v);
	}
	if (rule.auth) out.set('cache-control', 'private, no-store');
	const body =
		upstream.status === 204 || upstream.status === 304 ? null : await upstream.arrayBuffer();
	return new Response(body, { status: upstream.status, headers: out });
};

export const GET = proxy;
export const POST = proxy;
export const PUT = proxy;
export const PATCH = proxy;
export const DELETE = proxy;
