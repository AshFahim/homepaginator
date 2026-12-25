/**
 * Editor state: the immutable document ($state.raw), selection/viewport (not in history),
 * transient drag-and-drop previews, and snapshot undo/redo.
 */
import type { HomepageConfig, Section } from '#lib/schemas/config.ts';
import { apply, CommandError, type Command } from './commands.ts';
import { History } from './history.ts';
import { getNode, isSection, nodeLabel, PAGE, type AnyNode, type ParentId } from './doc.ts';
import { newId } from './doc.ts';

export type Viewport = 'desktop' | 'tablet' | 'mobile';
export const VIEWPORT_WIDTH: Record<Viewport, number> = { desktop: 1280, tablet: 768, mobile: 390 };

export interface DispatchOptions {
	label?: string;
	coalesceKey?: string;
}

export class EditorState {
	doc = $state.raw<HomepageConfig>(null as unknown as HomepageConfig);
	selectedId = $state<string | null>(null);
	viewport = $state<Viewport>('desktop');
	previewMode = $state(false);
	/** Transient per-zone item lists while dragging (never saved, never in history). */
	dndOverrides = $state.raw<Record<ParentId, (Section | AnyNode)[]>>({});
	dragging = $state(false);
	announcement = $state('');
	canUndo = $state(false);
	canRedo = $state(false);
	lastError = $state<string | null>(null);

	private history = new History();
	// Plain callbacks, not reactive state.
	// eslint-disable-next-line svelte/prefer-svelte-reactivity
	private listeners = new Set<(doc: HomepageConfig) => void>();

	constructor(initial: HomepageConfig) {
		this.doc = initial;
	}

	/** Document as rendered by the canvas (drag previews applied). */
	viewDoc = $derived.by(() => applyOverrides(this.doc, this.dndOverrides));

	selected = $derived(this.selectedId ? getNode(this.doc, this.selectedId) : null);

	onChange(fn: (doc: HomepageConfig) => void) {
		this.listeners.add(fn);
		return () => this.listeners.delete(fn);
	}

	private commit(next: HomepageConfig, before: HomepageConfig, opts: DispatchOptions) {
		this.doc = next;
		this.history.push({
			before,
			after: next,
			label: opts.label ?? 'Edit',
			selection: this.selectedId,
			coalesceKey: opts.coalesceKey,
			at: Date.now()
		});
		this.syncHistoryFlags();
		for (const l of this.listeners) l(next);
	}

	/** Applies a command. Returns false (and records the error) if it was rejected. */
	dispatch(cmd: Command, opts: DispatchOptions = {}): boolean {
		try {
			const before = this.doc;
			const result = apply(before, cmd);
			this.commit(result.doc, before, opts);
			if (result.select !== undefined) this.selectedId = result.select;
			if (this.selectedId && !getNode(this.doc, this.selectedId)) this.selectedId = null;
			this.lastError = null;
			return true;
		} catch (err) {
			if (err instanceof CommandError) {
				this.lastError = err.message;
				this.announce(err.message);
				return false;
			}
			throw err;
		}
	}

	undo() {
		const e = this.history.undo();
		if (!e) return;
		this.doc = e.before;
		this.selectedId = e.selection && getNode(this.doc, e.selection) ? e.selection : null;
		this.syncHistoryFlags();
		this.announce(`Undid ${e.label.toLowerCase()}`);
		for (const l of this.listeners) l(this.doc);
	}

	redo() {
		const e = this.history.redo();
		if (!e) return;
		this.doc = e.after;
		if (this.selectedId && !getNode(this.doc, this.selectedId)) this.selectedId = null;
		this.syncHistoryFlags();
		this.announce(`Redid ${e.label.toLowerCase()}`);
		for (const l of this.listeners) l(this.doc);
	}

	/** Replace the whole document (conflict resolution / version restore). Clears history. */
	replace(doc: HomepageConfig, notify = false) {
		this.doc = doc;
		this.history.clear();
		this.syncHistoryFlags();
		if (this.selectedId && !getNode(doc, this.selectedId)) this.selectedId = null;
		if (notify) for (const l of this.listeners) l(doc);
	}

	select(id: string | null) {
		this.selectedId = id;
	}

	announce(message: string) {
		// Re-set so identical consecutive messages are announced again.
		this.announcement = '';
		queueMicrotask(() => (this.announcement = message));
	}

	describe(id: string): string {
		const node = getNode(this.doc, id);
		return node ? nodeLabel(node) : 'item';
	}

	private syncHistoryFlags() {
		this.canUndo = this.history.canUndo;
		this.canRedo = this.history.canRedo;
	}
}

/** Applies DnD preview lists to a document copy, adapting nodes to each zone's shape. */
export function applyOverrides(
	doc: HomepageConfig,
	overrides: Record<ParentId, (Section | AnyNode)[]>
): HomepageConfig {
	const keys = Object.keys(overrides);
	if (!keys.length) return doc;
	const out: HomepageConfig = { ...doc, sections: doc.sections.slice() };
	if (overrides[PAGE]) {
		out.sections = overrides[PAGE].map((n) => (isSection(n) ? n : asWidgetSection(n)));
	}
	out.sections = out.sections.map((s) => {
		const items = overrides[s.id];
		if (!items || s.type === 'widget') return s;
		if (s.type === 'shortcut_group')
			return {
				...s,
				components: items.filter(
					(n): n is Extract<AnyNode, { type: 'shortcut' }> => !isSection(n) && n.type === 'shortcut'
				)
			};
		return {
			...s,
			components: items.map((n) =>
				isSection(n) ? (n.type === 'widget' ? { ...n.component, id: n.id } : placeholder(n.id)) : n
			) as never
		};
	});
	return out;
}

function asWidgetSection(node: AnyNode): Section {
	if (node.type === 'shortcut') {
		return {
			id: node.id,
			type: 'shortcut_group',
			layout: { type: 'grid', columns: 4, gap: 14 },
			components: [{ ...node, id: newId('shortcut') }]
		};
	}
	return { id: node.id, type: 'widget', component: node };
}

function placeholder(id: string): AnyNode {
	return { id, type: 'spacer', properties: { height: 48 } };
}
