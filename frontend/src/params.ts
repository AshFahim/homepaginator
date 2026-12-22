import { defineParams } from '@sveltejs/kit/params';

export const USERNAME_RE = /^[a-z0-9](?:[a-z0-9-]{1,30}[a-z0-9])$/;
export const SLUG_RE = /^[a-z0-9](?:[a-z0-9-]{1,62}[a-z0-9])$/;
export const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

/** Reject malformed params before any load function runs (→ 404). */
export const params = defineParams({
	username: (p) => (USERNAME_RE.test(p) ? p : undefined),
	slug: (p) => (SLUG_RE.test(p) ? p : undefined),
	uuid: (p) => (UUID_RE.test(p) ? p : undefined)
});
