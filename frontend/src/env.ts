import { defineEnvVars } from '@sveltejs/kit/env';
import { z } from 'zod';

const origin = z.url().transform((v) => new URL(v).origin);

/** Environment variables, validated at startup. Private ones never reach the browser. */
export const variables = defineEnvVars({
	API_INTERNAL_URL: {
		schema: origin,
		description: 'Server-to-server URL of the Rust API (never exposed to browsers).'
	},
	PUBLIC_APP_ORIGIN: { public: true, schema: origin, description: 'Public origin of this app.' },
	PUBLIC_SANDBOX_ORIGIN: {
		public: true,
		schema: origin,
		description: 'Isolated origin serving custom HTML (must be a different site).'
	},
	PUBLIC_ASSET_ORIGIN: {
		public: true,
		schema: origin,
		description: 'Origin serving uploaded images.'
	}
});
