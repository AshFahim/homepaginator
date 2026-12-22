import type { User } from '#lib/types/api.ts';

declare global {
	namespace App {
		interface Locals {
			requestId: string;
			user: User | null;
			/** Opaque session token from the HttpOnly cookie. Server-only. */
			sessionToken: string | null;
		}
		interface Error {
			status: number;
			message: string;
			requestId?: string;
		}
	}
}

declare module 'svelte/elements' {
	// svelte-dnd-action zone events (used through attachments in #lib/editor).
	// The type parameter must match svelte/elements' declaration for interface merging.
	// eslint-disable-next-line @typescript-eslint/no-unused-vars
	interface HTMLAttributes<T> {
		onconsider?: (
			e: CustomEvent<import('svelte-dnd-action').DndEvent<import('#lib/editor/dnd.ts').DndItem>>
		) => void;
		onfinalize?: (
			e: CustomEvent<import('svelte-dnd-action').DndEvent<import('#lib/editor/dnd.ts').DndItem>>
		) => void;
	}
}

export {};
