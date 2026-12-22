import type { ErrorEnvelope, Violation } from '#lib/types/api.ts';

/** An error returned by the Rust API, parsed from the standard error envelope. */
export class ApiError extends Error {
	readonly status: number;
	readonly code: string;
	readonly details: unknown;
	readonly requestId: string | null;

	constructor(
		status: number,
		code: string,
		message: string,
		details?: unknown,
		requestId?: string | null
	) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
		this.code = code;
		this.details = details;
		this.requestId = requestId ?? null;
	}

	/** Field violations for 422 responses. */
	get violations(): Violation[] {
		return Array.isArray(this.details) ? (this.details as Violation[]) : [];
	}

	static network(): ApiError {
		return new ApiError(0, 'network_error', 'Could not reach the server. Check your connection.');
	}
}

function isEnvelope(value: unknown): value is ErrorEnvelope {
	return (
		typeof value === 'object' &&
		value !== null &&
		'error' in value &&
		typeof (value as ErrorEnvelope).error?.code === 'string'
	);
}

/** Turns a non-2xx response into an ApiError. Never exposes raw upstream bodies. */
export async function toApiError(res: Response): Promise<ApiError> {
	let body: unknown = null;
	try {
		body = await res.json();
	} catch {
		/* non-JSON error body */
	}
	if (isEnvelope(body)) {
		const e = body.error;
		return new ApiError(res.status, e.code, e.message, e.details, e.request_id);
	}
	return new ApiError(res.status, 'http_error', `Request failed (${res.status}).`);
}

/** Maps API violations (JSON Pointer paths like `/email`) to a field → message record. */
export function fieldErrors(error: ApiError): Record<string, string[]> {
	const out: Record<string, string[]> = {};
	for (const v of error.violations) {
		const field = v.path.split('/').filter(Boolean)[0] ?? '_form';
		(out[field] ??= []).push(v.message);
	}
	return out;
}
