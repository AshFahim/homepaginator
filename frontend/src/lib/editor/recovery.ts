/** Crash recovery: unsaved editor documents mirrored to IndexedDB (no tokens, no secrets). */
import type { HomepageConfig } from '#lib/schemas/config.ts';

export interface LocalDraft {
	doc: HomepageConfig;
	baseRevision: number;
	savedAt: number;
}

const DB = 'homepaginator';
const STORE = 'drafts';

function open(): Promise<IDBDatabase | null> {
	if (typeof indexedDB === 'undefined') return Promise.resolve(null);
	return new Promise((resolve) => {
		const req = indexedDB.open(DB, 1);
		req.onupgradeneeded = () => req.result.createObjectStore(STORE);
		req.onsuccess = () => resolve(req.result);
		req.onerror = () => resolve(null);
	});
}

async function tx<T>(
	mode: IDBTransactionMode,
	fn: (s: IDBObjectStore) => IDBRequest<T>
): Promise<T | null> {
	const db = await open();
	if (!db) return null;
	return new Promise((resolve) => {
		const t = db.transaction(STORE, mode);
		const req = fn(t.objectStore(STORE));
		req.onsuccess = () => resolve(req.result);
		req.onerror = () => resolve(null);
		t.oncomplete = () => db.close();
	});
}

export const recovery = {
	get: (key: string) =>
		tx<LocalDraft | undefined>(
			'readonly',
			(s) => s.get(key) as IDBRequest<LocalDraft | undefined>
		).then((v) => v ?? null),
	put: (key: string, value: LocalDraft) =>
		tx('readwrite', (s) => s.put(value, key)).then(() => undefined),
	remove: (key: string) => tx('readwrite', (s) => s.delete(key)).then(() => undefined)
};

/** Coalesces rapid writes (autosave reports every change). */
export function throttledRecovery(key: string, delayMs = 800) {
	let timer: ReturnType<typeof setTimeout> | null = null;
	let pending: LocalDraft | null | undefined;
	return (doc: HomepageConfig | null, revision: number) => {
		pending = doc ? { doc, baseRevision: revision, savedAt: Date.now() } : null;
		if (timer) clearTimeout(timer);
		timer = setTimeout(
			() => {
				timer = null;
				if (pending) void recovery.put(key, pending);
				else void recovery.remove(key);
			},
			pending ? delayMs : 0
		);
	};
}
