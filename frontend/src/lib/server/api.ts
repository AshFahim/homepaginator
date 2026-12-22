import { API_INTERNAL_URL } from '$app/env/private';
import { ApiError, toApiError } from '#lib/api/errors.ts';

/** Server-only API access. The browser never sees the API origin or the session token. */
export interface ApiContext {
	fetch: typeof fetch;
	token: string | null;
	requestId?: string;
	/** End-user IP, forwarded so the API's per-IP rate limits see real clients, not the BFF. */
	clientAddress?: string;
}

export async function apiRequest(
	ctx: ApiContext,
	method: string,
	path: string,
	body?: unknown,
	headers: Record<string, string> = {}
): Promise<Response> {
	const h: Record<string, string> = { accept: 'application/json', ...headers };
	if (ctx.token) h.authorization = `Bearer ${ctx.token}`;
	if (ctx.requestId) h['x-request-id'] = ctx.requestId;
	if (ctx.clientAddress) h['x-forwarded-for'] = ctx.clientAddress;
	let payload: BodyInit | undefined;
	if (body !== undefined) {
		h['content-type'] = 'application/json';
		payload = JSON.stringify(body);
	}
	try {
		return await ctx.fetch(`${API_INTERNAL_URL}/api/v1${path}`, {
			method,
			headers: h,
			body: payload
		});
	} catch {
		throw ApiError.network();
	}
}

export async function api<T>(
	ctx: ApiContext,
	method: string,
	path: string,
	body?: unknown
): Promise<T> {
	const res = await apiRequest(ctx, method, path, body);
	if (!res.ok) throw await toApiError(res);
	if (res.status === 204) return undefined as T;
	return (await res.json()) as T;
}

export function ctxFrom(event: {
	fetch: typeof fetch;
	locals: App.Locals;
	getClientAddress?: () => string;
}): ApiContext {
	let clientAddress: string | undefined;
	try {
		clientAddress = event.getClientAddress?.();
	} catch {
		clientAddress = undefined;
	}
	return {
		fetch: event.fetch,
		token: event.locals.sessionToken,
		requestId: event.locals.requestId,
		clientAddress
	};
}
