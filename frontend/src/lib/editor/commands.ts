/**
 * Pure editor commands: (doc, command) → new doc. Throws CommandError instead of ever
 * producing an invalid structure. No Svelte or DOM imports.
 */
import type { Component, HomepageConfig, Section, Theme } from '#lib/schemas/config.ts';
import {
	MAX_COMPONENTS_PER_SECTION,
	MAX_CUSTOM_HTML,
	MAX_SEARCH,
	MAX_SECTIONS,
	MAX_TOTAL_COMPONENTS,
	MAX_BOOKMARK_ITEMS
} from '#lib/schemas/config.ts';
import {
	PAGE,
	type AnyNode,
	type ParentId,
	canContain,
	childrenOf,
	clone,
	countComponents,
	countType,
	getNode,
	idsIn,
	isSection,
	locate,
	newId,
	parentKind,
	parentOf,
	withFreshIds
} from './doc.ts';

export class CommandError extends Error {
	constructor(message: string) {
		super(message);
		this.name = 'CommandError';
	}
}

export type Command =
	| { kind: 'insert'; node: Section | AnyNode; parentId: ParentId; index: number }
	| { kind: 'move'; id: string; toParentId: ParentId; toIndex: number }
	| { kind: 'update_props'; id: string; patch: Record<string, unknown> }
	| { kind: 'update_node'; id: string; patch: Record<string, unknown> }
	| { kind: 'update_theme'; patch: Partial<Theme> }
	| {
			kind: 'update_page';
			patch: {
				metadata?: Partial<HomepageConfig['metadata']>;
				layout?: Partial<HomepageConfig['layout']>;
			};
	  }
	| { kind: 'delete'; id: string }
	| { kind: 'duplicate'; id: string }
	| { kind: 'replace'; doc: HomepageConfig };

export interface ApplyResult {
	doc: HomepageConfig;
	/** Node to select after the command (if any). */
	select?: string | null;
}

/** Mutable access to a parent's child array inside a cloned document. */
function childArray(doc: HomepageConfig, parentId: ParentId): (Section | AnyNode)[] {
	if (parentId === PAGE) return doc.sections;
	const node = getNode(doc, parentId);
	if (node && (node.type === 'shortcut_group' || node.type === 'content'))
		return node.components as AnyNode[];
	if (node && node.type === 'bookmark_collection') return node.properties.items;
	throw new CommandError('That location does not accept items.');
}

/** Converts a node so it fits in the target parent (widget wrap/unwrap), or throws. */
function adapt(node: Section | AnyNode, kind: ReturnType<typeof parentKind>): Section | AnyNode {
	if (!kind) throw new CommandError('That location no longer exists.');
	if (kind === 'page') {
		if (isSection(node)) return node;
		if (node.type === 'shortcut') {
			return {
				id: newId('section'),
				type: 'shortcut_group',
				layout: { type: 'grid', columns: 4, gap: 14 },
				components: [node]
			} satisfies Section;
		}
		return { id: newId('section'), type: 'widget', component: node as Component } satisfies Section;
	}
	if (isSection(node)) {
		if (kind === 'content' && node.type === 'widget') return node.component;
		throw new CommandError('Sections can only be placed on the page.');
	}
	if (!canContain(kind, node)) {
		throw new CommandError(
			kind === 'content' ? 'This item cannot go here.' : 'Only shortcuts can be placed in a group.'
		);
	}
	return node;
}

function checkLimits(doc: HomepageConfig) {
	if (doc.sections.length > MAX_SECTIONS)
		throw new CommandError(`A homepage can have at most ${MAX_SECTIONS} sections.`);
	for (const s of doc.sections) {
		if (s.type !== 'widget' && s.components.length > MAX_COMPONENTS_PER_SECTION) {
			throw new CommandError(`A section can hold at most ${MAX_COMPONENTS_PER_SECTION} items.`);
		}
	}
	if (countComponents(doc) > MAX_TOTAL_COMPONENTS)
		throw new CommandError(`A homepage can hold at most ${MAX_TOTAL_COMPONENTS} components.`);
	if (countType(doc, 'search') > MAX_SEARCH)
		throw new CommandError(`At most ${MAX_SEARCH} search bars per homepage.`);
	if (countType(doc, 'custom_html') > MAX_CUSTOM_HTML)
		throw new CommandError(`At most ${MAX_CUSTOM_HTML} custom HTML blocks per homepage.`);
}

/** Removes a node from its parent; a widget section left empty is removed too. */
function detach(doc: HomepageConfig, id: string): Section | AnyNode {
	const loc = locate(doc, id);
	if (!loc) throw new CommandError('That item no longer exists.');
	switch (loc.kind) {
		case 'section':
			return doc.sections.splice(loc.index, 1)[0];
		case 'widget': {
			const section = doc.sections.splice(loc.sectionIndex, 1)[0];
			if (section.type !== 'widget') throw new CommandError('Unexpected structure.');
			return section.component;
		}
		case 'item': {
			const s = doc.sections[loc.sectionIndex];
			if (s.type === 'widget') throw new CommandError('Unexpected structure.');
			return (s.components as AnyNode[]).splice(loc.index, 1)[0];
		}
		case 'bookmark': {
			const p = parentOf(doc, id);
			if (!p) throw new CommandError('That item no longer exists.');
			return childArray(doc, p.parentId).splice(loc.index, 1)[0];
		}
	}
}

function clampIndex(index: number, length: number) {
	return Math.max(0, Math.min(Number.isFinite(index) ? Math.floor(index) : length, length));
}

function bookmarkLimit(doc: HomepageConfig, parentId: ParentId) {
	const node = getNode(doc, parentId);
	if (node?.type === 'bookmark_collection' && node.properties.items.length > MAX_BOOKMARK_ITEMS) {
		throw new CommandError(`A collection can hold at most ${MAX_BOOKMARK_ITEMS} bookmarks.`);
	}
}

export function apply(input: HomepageConfig, cmd: Command): ApplyResult {
	if (cmd.kind === 'replace') return { doc: clone(cmd.doc), select: null };
	const doc = clone(input);
	switch (cmd.kind) {
		case 'insert': {
			const existing = new Set(allIds(doc));
			if (idsIn(cmd.node).some((id) => existing.has(id)))
				throw new CommandError('Duplicate component id.');
			const kind = parentKind(doc, cmd.parentId);
			const node = adapt(clone(cmd.node), kind);
			const list = childArray(doc, cmd.parentId);
			list.splice(clampIndex(cmd.index, list.length), 0, node);
			bookmarkLimit(doc, cmd.parentId);
			checkLimits(doc);
			return {
				doc,
				select: isSection(node) && node.type === 'widget' ? node.component.id : node.id
			};
		}
		case 'move': {
			if (cmd.toParentId !== PAGE) {
				const target = getNode(doc, cmd.toParentId);
				const moving = getNode(doc, cmd.id);
				if (!target || !moving) throw new CommandError('That item no longer exists.');
				if (idsIn(moving).includes(cmd.toParentId))
					throw new CommandError('An item cannot be moved into itself.');
			}
			const from = parentOf(doc, cmd.id);
			if (!from) throw new CommandError('That item no longer exists.');
			const kind = parentKind(doc, cmd.toParentId);
			const node = detach(doc, cmd.id);
			const adapted = adapt(node, kind);
			const list = childArray(doc, cmd.toParentId);
			list.splice(clampIndex(cmd.toIndex, list.length), 0, adapted);
			bookmarkLimit(doc, cmd.toParentId);
			checkLimits(doc);
			return { doc, select: cmd.id };
		}
		case 'update_props': {
			const node = getNode(doc, cmd.id);
			if (!node || isSection(node)) throw new CommandError('That item no longer exists.');
			(node as { properties: Record<string, unknown> }).properties = prune({
				...(node.properties as Record<string, unknown>),
				...cmd.patch
			});
			checkLimits(doc);
			return { doc };
		}
		case 'update_node': {
			const node = getNode(doc, cmd.id) as Record<string, unknown> | null;
			if (!node) throw new CommandError('That item no longer exists.');
			for (const [k, v] of Object.entries(cmd.patch)) {
				if (
					k === 'id' ||
					k === 'type' ||
					k === 'components' ||
					k === 'component' ||
					k === 'properties'
				)
					continue;
				if (v === undefined || v === null) delete node[k];
				else node[k] = v;
			}
			return { doc };
		}
		case 'update_theme': {
			doc.theme = prune<Theme>({ ...doc.theme, ...cmd.patch });
			return { doc };
		}
		case 'update_page': {
			if (cmd.patch.metadata)
				doc.metadata = prune<HomepageConfig['metadata']>({
					...doc.metadata,
					...cmd.patch.metadata
				});
			if (cmd.patch.layout) doc.layout = { ...doc.layout, ...cmd.patch.layout };
			return { doc };
		}
		case 'delete': {
			detach(doc, cmd.id);
			return { doc, select: null };
		}
		case 'duplicate': {
			const node = getNode(doc, cmd.id);
			const where = parentOf(doc, cmd.id);
			if (!node || !where) throw new CommandError('That item no longer exists.');
			const loc = locate(doc, cmd.id);
			// Duplicating a widget's component duplicates its whole widget section.
			const source = loc?.kind === 'widget' ? doc.sections[loc.sectionIndex] : node;
			const copy = withFreshIds(source);
			childArray(doc, where.parentId).splice(where.index + 1, 0, copy);
			bookmarkLimit(doc, where.parentId);
			checkLimits(doc);
			return { doc, select: copy.type === 'widget' ? copy.component.id : copy.id };
		}
	}
}

function allIds(doc: HomepageConfig): string[] {
	return doc.sections.flatMap((s) => idsIn(s));
}

/** Drops keys explicitly set to undefined/null so optional fields disappear cleanly. */
function prune<T extends object>(obj: T): T {
	const rec = obj as Record<string, unknown>;
	for (const k of Object.keys(rec)) if (rec[k] === undefined || rec[k] === null) delete rec[k];
	return obj;
}

/** Index of a node within its parent (for keyboard move up/down). */
export function siblingInfo(
	doc: HomepageConfig,
	id: string
): { parentId: ParentId; index: number; count: number } | null {
	const p = parentOf(doc, id);
	if (!p) return null;
	return { ...p, count: childrenOf(doc, p.parentId).length };
}
