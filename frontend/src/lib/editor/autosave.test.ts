import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Autosave, type AutosaveTransport } from './autosave.svelte.ts';
import { ApiError } from '#lib/api/errors.ts';
import type { HomepageConfig } from '#lib/schemas/config.ts';

const base = (name: string): HomepageConfig => ({
	schema_version: 1,
	metadata: { name },
	theme: {
		mode: 'dark',
		background: { type: 'solid', value: '#000000' },
		accent: '#ffffff',
		font_family: 'inter',
		radius: 8
	},
	layout: { type: 'stack', max_width: 960, gap: 16 },
	sections: []
});

function transport() {
	let rev = 1;
	let server: unknown = base('A');
	const t = {
		save: vi.fn(async (doc: HomepageConfig, revision: number) => {
			if (revision !== rev) throw new ApiError(409, 'revision_mismatch', 'conflict');
			server = doc;
			rev++;
			return { configuration: doc, draft_revision: rev, schema_version: 1 };
		}),
		load: vi.fn(async () => ({ configuration: server, draft_revision: rev, schema_version: 1 })),
		bumpServer(doc: HomepageConfig) {
			server = doc;
			rev++;
		}
	};
	return t as typeof t & AutosaveTransport;
}

describe('Autosave', () => {
	beforeEach(() => vi.useFakeTimers());
	afterEach(() => vi.useRealTimers());

	it('debounces bursts into one request', async () => {
		const t = transport();
		const a = new Autosave(t, base('A'), 1, { now: () => Date.now() });
		a.change(base('B'));
		a.change(base('C'));
		a.change(base('D'));
		expect(a.status).toBe('dirty');
		await vi.advanceTimersByTimeAsync(999);
		expect(t.save).not.toHaveBeenCalled();
		await vi.advanceTimersByTimeAsync(10);
		expect(t.save).toHaveBeenCalledTimes(1);
		expect(t.save.mock.calls[0][0].metadata.name).toBe('D');
		expect(a.status).toBe('saved');
		expect(a.revision).toBe(2);
	});

	it('forces a save after the max wait even while typing continuously', async () => {
		const t = transport();
		const a = new Autosave(t, base('A'), 1, { now: () => Date.now() });
		for (let i = 0; i < 25; i++) {
			a.change(base(`v${i}`));
			await vi.advanceTimersByTimeAsync(500);
		}
		expect(t.save).toHaveBeenCalled();
	});

	it('does nothing when the document returns to the saved state', async () => {
		const t = transport();
		const a = new Autosave(t, base('A'), 1);
		a.change(base('B'));
		a.change(base('A'));
		await vi.advanceTimersByTimeAsync(2000);
		expect(t.save).not.toHaveBeenCalled();
		expect(a.status).toBe('saved');
	});

	it('keeps one request in flight and sends the latest document afterwards', async () => {
		const t = transport();
		let release!: () => void;
		t.save.mockImplementationOnce(
			(doc, revision) =>
				new Promise((resolve) => {
					release = () =>
						resolve({ configuration: doc, draft_revision: revision + 1, schema_version: 1 });
				})
		);
		const a = new Autosave(t, base('A'), 1);
		a.change(base('B'));
		const first = a.flush();
		a.change(base('C'));
		const second = a.flush();
		expect(t.save).toHaveBeenCalledTimes(1);
		release();
		await first;
		await second;
		expect(t.save).toHaveBeenCalledTimes(2);
		expect(t.save.mock.calls[1][0].metadata.name).toBe('C');
		expect(t.save.mock.calls[1][1]).toBe(2);
	});

	it('treats a 409 whose server copy equals ours as a lost response', async () => {
		const t = transport();
		const a = new Autosave(t, base('A'), 1);
		t.bumpServer(base('B')); // server already has our change (lost response)
		a.change(base('B'));
		await a.flush();
		expect(a.status).toBe('saved');
		expect(a.revision).toBe(2);
	});

	it('pauses on a real conflict and resolves by overwriting', async () => {
		const t = transport();
		const a = new Autosave(t, base('A'), 1);
		t.bumpServer(base('Other tab'));
		a.change(base('Mine'));
		await a.flush();
		expect(a.status).toBe('conflict');
		expect(a.conflict?.revision).toBe(2);
		a.change(base('Mine 2'));
		await vi.advanceTimersByTimeAsync(2000);
		expect(t.save).toHaveBeenCalledTimes(1);
		a.overwriteServer();
		await vi.advanceTimersByTimeAsync(0);
		await a.flush();
		expect(a.status).toBe('saved');
		expect(t.save.mock.lastCall?.[0].metadata.name).toBe('Mine 2');
	});

	it('does not retry 422 and exposes violations', async () => {
		const t = transport();
		t.save.mockRejectedValueOnce(
			new ApiError(422, 'validation_failed', 'bad', [
				{ path: '/x', code: 'invalid_url', message: 'Bad URL' }
			])
		);
		const a = new Autosave(t, base('A'), 1);
		a.change(base('B'));
		await a.flush();
		expect(a.status).toBe('invalid');
		expect(a.violations[0].path).toBe('/x');
		await vi.advanceTimersByTimeAsync(60_000);
		expect(t.save).toHaveBeenCalledTimes(1);
	});

	it('retries network errors with exponential backoff', async () => {
		const t = transport();
		t.save.mockRejectedValueOnce(ApiError.network()).mockRejectedValueOnce(ApiError.network());
		const a = new Autosave(t, base('A'), 1, { random: () => 1 });
		a.change(base('B'));
		await a.flush();
		expect(a.status).toBe('retrying');
		await vi.advanceTimersByTimeAsync(1000);
		expect(t.save).toHaveBeenCalledTimes(2);
		await vi.advanceTimersByTimeAsync(1999);
		expect(t.save).toHaveBeenCalledTimes(2);
		await vi.advanceTimersByTimeAsync(1);
		expect(t.save).toHaveBeenCalledTimes(3);
		expect(a.status).toBe('saved');
	});

	it('mirrors unsaved work locally and clears it once saved', async () => {
		const t = transport();
		const persisted: (HomepageConfig | null)[] = [];
		const a = new Autosave(t, base('A'), 1, { onPersistLocal: (d) => persisted.push(d) });
		a.change(base('B'));
		await a.flush();
		expect(persisted[0]?.metadata.name).toBe('B');
		expect(persisted.at(-1)).toBeNull();
	});
});

describe('History', async () => {
	const { History } = await import('./history.ts');
	it('coalesces same-key edits inside the window and caps size', () => {
		const h = new History(3, 750);
		const d = (n: string) => base(n);
		h.push({ before: d('a'), after: d('b'), label: 'x', selection: null, coalesceKey: 'k', at: 0 });
		h.push({
			before: d('b'),
			after: d('c'),
			label: 'x',
			selection: null,
			coalesceKey: 'k',
			at: 500
		});
		expect(h.size).toBe(1);
		h.push({
			before: d('c'),
			after: d('d'),
			label: 'x',
			selection: null,
			coalesceKey: 'k',
			at: 2000
		});
		expect(h.size).toBe(2);
		for (let i = 0; i < 5; i++)
			h.push({ before: d('e'), after: d('f'), label: 'y', selection: null, at: 3000 + i });
		expect(h.size).toBe(3);
		const e = h.undo();
		expect(e?.after.metadata.name).toBe('f');
		expect(h.canRedo).toBe(true);
		h.push({ before: d('e'), after: d('g'), label: 'z', selection: null, at: 9999 });
		expect(h.canRedo).toBe(false);
	});
});
