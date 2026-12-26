/**
 * Autosave state machine:
 *   change → debounce (1 s, max wait 10 s) → flush → PUT with If-Match: "<revision>"
 *   200: new revision; 409: compare with server (lost response?) else pause → conflict;
 *   422: show violations, no retry; 401: session expired; network/5xx: exponential backoff.
 * One request in flight; the latest document always wins; requests never reorder.
 */
import type { HomepageConfig } from '#lib/schemas/config.ts';
import { MAX_CONFIG_BYTES } from '#lib/schemas/config.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { ConfigurationResponse, Violation } from '#lib/types/api.ts';

export type SaveStatus =
	'saved' | 'dirty' | 'saving' | 'retrying' | 'error' | 'conflict' | 'invalid' | 'unauthenticated';

export interface AutosaveTransport {
	save(configuration: HomepageConfig, revision: number): Promise<ConfigurationResponse>;
	load(): Promise<ConfigurationResponse>;
}

export interface AutosaveOptions {
	debounceMs?: number;
	maxWaitMs?: number;
	maxBackoffMs?: number;
	now?: () => number;
	random?: () => number;
	onSaved?: (revision: number) => void;
	onPersistLocal?: (doc: HomepageConfig | null, revision: number) => void;
}

const stable = (v: unknown) => JSON.stringify(v);

export class Autosave {
	status = $state<SaveStatus>('saved');
	revision = $state(0);
	lastSavedAt = $state<number | null>(null);
	violations = $state<Violation[]>([]);
	errorMessage = $state<string | null>(null);
	/** Server document when a conflict was detected. */
	conflict = $state<{ configuration: unknown; revision: number } | null>(null);

	private latest: HomepageConfig;
	private savedJson: string;
	private debounceTimer: ReturnType<typeof setTimeout> | null = null;
	private firstDirtyAt: number | null = null;
	private retryTimer: ReturnType<typeof setTimeout> | null = null;
	private attempt = 0;
	private inFlight: Promise<void> | null = null;
	private paused = false;
	private readonly o: Required<Omit<AutosaveOptions, 'onSaved' | 'onPersistLocal'>> &
		Pick<AutosaveOptions, 'onSaved' | 'onPersistLocal'>;

	constructor(
		private readonly transport: AutosaveTransport,
		initial: HomepageConfig,
		revision: number,
		options: AutosaveOptions = {}
	) {
		this.latest = initial;
		this.savedJson = stable(initial);
		this.revision = revision;
		this.o = {
			debounceMs: options.debounceMs ?? 1000,
			maxWaitMs: options.maxWaitMs ?? 10_000,
			maxBackoffMs: options.maxBackoffMs ?? 30_000,
			now: options.now ?? (() => Date.now()),
			random: options.random ?? Math.random,
			onSaved: options.onSaved,
			onPersistLocal: options.onPersistLocal
		};
	}

	get dirty(): boolean {
		return stable(this.latest) !== this.savedJson;
	}

	/** Call after every document change. */
	change(doc: HomepageConfig) {
		this.latest = doc;
		if (!this.dirty) {
			if (this.status === 'dirty') this.status = 'saved';
			return;
		}
		this.o.onPersistLocal?.(doc, this.revision);
		if (this.paused) return;
		if (this.status !== 'saving' && this.status !== 'retrying') this.status = 'dirty';
		const now = this.o.now();
		this.firstDirtyAt ??= now;
		if (this.debounceTimer) clearTimeout(this.debounceTimer);
		const waited = now - this.firstDirtyAt;
		const delay =
			waited >= this.o.maxWaitMs ? 0 : Math.min(this.o.debounceMs, this.o.maxWaitMs - waited);
		this.debounceTimer = setTimeout(() => void this.flush(), delay);
	}

	/** Saves now (manual save, navigation). Resolves when the latest document is persisted or fails. */
	async flush(): Promise<void> {
		if (this.debounceTimer) clearTimeout(this.debounceTimer);
		this.debounceTimer = null;
		if (this.retryTimer) clearTimeout(this.retryTimer);
		this.retryTimer = null;
		if (this.paused) return;
		if (this.inFlight) {
			await this.inFlight;
			if (this.dirty && !this.paused) return this.flush();
			return;
		}
		if (!this.dirty) {
			if (this.status !== 'error' && this.status !== 'invalid') this.status = 'saved';
			return;
		}
		const sending = this.latest;
		const json = stable(sending);
		if (new TextEncoder().encode(json).length > MAX_CONFIG_BYTES) {
			this.status = 'invalid';
			this.violations = [
				{
					path: '',
					code: 'too_large',
					message: 'This homepage is larger than 256 KiB. Remove some content to save.'
				}
			];
			return;
		}
		this.firstDirtyAt = null;
		this.status = 'saving';
		this.inFlight = this.send(sending, json).finally(() => (this.inFlight = null));
		await this.inFlight;
		if (this.dirty && !this.paused && (this.status as SaveStatus) === 'saved') {
			this.status = 'dirty';
			return this.flush();
		}
	}

	private async send(doc: HomepageConfig, json: string) {
		try {
			const res = await this.transport.save(doc, this.revision);
			this.acceptSaved(json, res.draft_revision);
		} catch (err) {
			await this.handleError(err, json);
		}
	}

	private acceptSaved(json: string, revision: number) {
		this.savedJson = json;
		this.revision = revision;
		this.lastSavedAt = this.o.now();
		this.attempt = 0;
		this.violations = [];
		this.errorMessage = null;
		this.status = this.dirty ? 'dirty' : 'saved';
		if (!this.dirty) this.o.onPersistLocal?.(null, revision);
		this.o.onSaved?.(revision);
	}

	private async handleError(err: unknown, json: string) {
		if (err instanceof ApiError) {
			if (err.status === 409 && err.code === 'revision_mismatch') {
				try {
					const current = await this.transport.load();
					if (stable(current.configuration) === json) {
						// The previous save succeeded but its response was lost.
						this.acceptSaved(json, current.draft_revision);
						return;
					}
					this.paused = true;
					this.conflict = {
						configuration: current.configuration,
						revision: current.draft_revision
					};
					this.status = 'conflict';
				} catch {
					this.scheduleRetry('Could not check for changes made elsewhere.');
				}
				return;
			}
			if (err.status === 422) {
				this.violations = err.violations;
				this.errorMessage = err.violations[0]?.message ?? err.message;
				this.status = 'invalid';
				return;
			}
			if (err.status === 401) {
				this.status = 'unauthenticated';
				this.errorMessage = 'Your session expired. Sign in again in another tab, then retry.';
				return;
			}
			if (err.status === 413) {
				this.status = 'invalid';
				this.errorMessage = 'This homepage is too large to save.';
				return;
			}
			if (err.status === 404) {
				this.status = 'error';
				this.paused = true;
				this.errorMessage = 'This homepage no longer exists.';
				return;
			}
		}
		this.scheduleRetry(err instanceof ApiError ? err.message : 'Connection lost.');
	}

	private scheduleRetry(message: string) {
		this.attempt++;
		this.errorMessage = message;
		this.status = 'retrying';
		const base = Math.min(this.o.maxBackoffMs, 1000 * 2 ** (this.attempt - 1));
		const delay = Math.round(base / 2 + this.o.random() * (base / 2));
		this.retryTimer = setTimeout(() => void this.flush(), delay);
	}

	/** Manual retry after invalid/unauthenticated/error states. */
	retry() {
		if (this.status === 'conflict') return;
		this.paused = false;
		this.attempt = 0;
		void this.flush();
	}

	/** Conflict resolution: keep local changes and overwrite the server copy. */
	overwriteServer() {
		if (!this.conflict) return;
		this.revision = this.conflict.revision;
		this.conflict = null;
		this.paused = false;
		this.status = 'dirty';
		void this.flush();
	}

	/** Conflict resolution: adopt the server copy (caller replaces the editor document). */
	acceptServer(serverDoc: HomepageConfig, revision: number) {
		this.conflict = null;
		this.paused = false;
		this.latest = serverDoc;
		this.savedJson = stable(serverDoc);
		this.revision = revision;
		this.status = 'saved';
		this.o.onPersistLocal?.(null, revision);
	}

	/** After an external replacement (restore version) the server already has `doc`. */
	resetTo(doc: HomepageConfig, revision: number) {
		this.acceptServer(doc, revision);
	}

	destroy() {
		if (this.debounceTimer) clearTimeout(this.debounceTimer);
		if (this.retryTimer) clearTimeout(this.retryTimer);
	}
}
