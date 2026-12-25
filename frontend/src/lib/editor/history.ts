/**
 * Snapshot undo/redo. Documents are immutable, so storing references is cheap. Consecutive
 * edits with the same coalesce key within the window collapse into one undo step (typing).
 */
import type { HomepageConfig } from '#lib/schemas/config.ts';

export interface HistoryEntry {
	before: HomepageConfig;
	after: HomepageConfig;
	label: string;
	selection: string | null;
	coalesceKey?: string;
	at: number;
}

export class History {
	private undoStack: HistoryEntry[] = [];
	private redoStack: HistoryEntry[] = [];
	constructor(
		private readonly cap = 100,
		private readonly coalesceMs = 750
	) {}

	push(entry: HistoryEntry) {
		const last = this.undoStack.at(-1);
		if (
			last &&
			entry.coalesceKey &&
			last.coalesceKey === entry.coalesceKey &&
			entry.at - last.at <= this.coalesceMs
		) {
			last.after = entry.after;
			last.at = entry.at;
		} else {
			this.undoStack.push(entry);
			if (this.undoStack.length > this.cap) this.undoStack.shift();
		}
		this.redoStack = [];
	}

	undo(): HistoryEntry | undefined {
		const e = this.undoStack.pop();
		if (e) this.redoStack.push(e);
		return e;
	}

	redo(): HistoryEntry | undefined {
		const e = this.redoStack.pop();
		if (e) this.undoStack.push(e);
		return e;
	}

	get canUndo() {
		return this.undoStack.length > 0;
	}
	get canRedo() {
		return this.redoStack.length > 0;
	}
	get size() {
		return this.undoStack.length;
	}
	clear() {
		this.undoStack = [];
		this.redoStack = [];
	}
}
