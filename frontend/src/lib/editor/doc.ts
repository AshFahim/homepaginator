/**
 * Pure document helpers for the editor (no Svelte, no DOM). Documents are treated as
 * immutable: every command returns a new document.
 */
import type {
	Component,
	ComponentType,
	HomepageConfig,
	Section,
	ShortcutComponent
} from '#lib/schemas/config.ts';

export type AnyNode = Component | ShortcutComponent;
export type ParentId = string; // 'page' | section id | bookmark_collection component id
export const PAGE = 'page';

export type Location =
	| { kind: 'section'; index: number }
	| { kind: 'item'; sectionIndex: number; index: number }
	| { kind: 'widget'; sectionIndex: number }
	| {
			kind: 'bookmark';
			sectionIndex: number;
			path: 'item' | 'widget';
			compIndex: number;
			index: number;
	  };

/** `<prefix>-<10 random base36 chars>`; matches ^[a-z][a-z0-9_-]{0,63}$. */
export function newId(prefix: string): string {
	const bytes = new Uint8Array(10);
	crypto.getRandomValues(bytes);
	const rand = Array.from(bytes, (b) => (b % 36).toString(36)).join('');
	return `${prefix.replace(/_/g, '-')}-${rand}`;
}

export function clone<T>(value: T): T {
	return structuredClone(value);
}

export function locate(doc: HomepageConfig, id: string): Location | null {
	for (let s = 0; s < doc.sections.length; s++) {
		const section = doc.sections[s];
		if (section.id === id) return { kind: 'section', index: s };
		if (section.type === 'widget') {
			if (section.component.id === id) return { kind: 'widget', sectionIndex: s };
			if (section.component.type === 'bookmark_collection') {
				const i = section.component.properties.items.findIndex((x) => x.id === id);
				if (i >= 0)
					return { kind: 'bookmark', sectionIndex: s, path: 'widget', compIndex: 0, index: i };
			}
		} else {
			const list = section.components as AnyNode[];
			for (let c = 0; c < list.length; c++) {
				const node = list[c];
				if (node.id === id) return { kind: 'item', sectionIndex: s, index: c };
				if (node.type === 'bookmark_collection') {
					const i = node.properties.items.findIndex((x) => x.id === id);
					if (i >= 0)
						return { kind: 'bookmark', sectionIndex: s, path: 'item', compIndex: c, index: i };
				}
			}
		}
	}
	return null;
}

export function getNode(doc: HomepageConfig, id: string): Section | AnyNode | null {
	const loc = locate(doc, id);
	if (!loc) return null;
	const section = doc.sections['sectionIndex' in loc ? loc.sectionIndex : loc.index];
	switch (loc.kind) {
		case 'section':
			return doc.sections[loc.index];
		case 'item':
			return (section as Extract<Section, { components: unknown }>).components[loc.index];
		case 'widget':
			return (section as Extract<Section, { type: 'widget' }>).component;
		case 'bookmark': {
			const coll =
				loc.path === 'widget'
					? (section as Extract<Section, { type: 'widget' }>).component
					: (section as Extract<Section, { components: unknown }>).components[loc.compIndex];
			return coll.type === 'bookmark_collection' ? coll.properties.items[loc.index] : null;
		}
	}
}

export function isSection(node: Section | AnyNode): node is Section {
	return node.type === 'shortcut_group' || node.type === 'content' || node.type === 'widget';
}

export type ParentKind = 'page' | 'shortcut_group' | 'content' | 'bookmark_collection';

export function parentKind(doc: HomepageConfig, parentId: ParentId): ParentKind | null {
	if (parentId === PAGE) return 'page';
	const node = getNode(doc, parentId);
	if (!node) return null;
	if (node.type === 'shortcut_group' || node.type === 'content') return node.type;
	if (node.type === 'bookmark_collection') return 'bookmark_collection';
	return null;
}

/** Nesting rules (also enforced by server validation). */
export function canContain(parent: ParentKind, child: Section | AnyNode): boolean {
	if (parent === 'page') return true; // sections, or components that will be wrapped as widget sections
	if (isSection(child)) return parent === 'content' && child.type === 'widget';
	if (parent === 'shortcut_group' || parent === 'bookmark_collection')
		return child.type === 'shortcut';
	return true; // content accepts any component
}

/** Children list of a parent (sections for the page). */
export function childrenOf(doc: HomepageConfig, parentId: ParentId): (Section | AnyNode)[] {
	if (parentId === PAGE) return doc.sections;
	const node = getNode(doc, parentId);
	if (!node) return [];
	if (node.type === 'shortcut_group' || node.type === 'content')
		return node.components as AnyNode[];
	if (node.type === 'bookmark_collection') return node.properties.items;
	return [];
}

/** Returns the parent id of a node, plus its index there. */
export function parentOf(
	doc: HomepageConfig,
	id: string
): { parentId: ParentId; index: number } | null {
	const loc = locate(doc, id);
	if (!loc) return null;
	switch (loc.kind) {
		case 'section':
			return { parentId: PAGE, index: loc.index };
		case 'item':
			return { parentId: doc.sections[loc.sectionIndex].id, index: loc.index };
		case 'widget':
			return { parentId: PAGE, index: loc.sectionIndex };
		case 'bookmark': {
			const s = doc.sections[loc.sectionIndex];
			const coll =
				loc.path === 'widget' && s.type === 'widget'
					? s.component
					: s.type !== 'widget'
						? s.components[loc.compIndex]
						: null;
			return coll ? { parentId: coll.id, index: loc.index } : null;
		}
	}
}

/** Every id in a node subtree. */
export function idsIn(node: Section | AnyNode): string[] {
	const out = [node.id];
	if (node.type === 'shortcut_group' || node.type === 'content')
		for (const c of node.components as AnyNode[]) out.push(...idsIn(c));
	if (node.type === 'widget') out.push(...idsIn(node.component));
	if (node.type === 'bookmark_collection') for (const c of node.properties.items) out.push(c.id);
	return out;
}

/** Deep copy with fresh ids for the node and all descendants. */
export function withFreshIds<T extends Section | AnyNode>(node: T): T {
	const copy = clone(node) as Section | AnyNode;
	const visit = (n: Section | AnyNode) => {
		n.id = newId(
			n.type === 'shortcut_group' || n.type === 'content' || n.type === 'widget'
				? 'section'
				: n.type
		);
		if (n.type === 'shortcut_group' || n.type === 'content')
			(n.components as AnyNode[]).forEach(visit);
		if (n.type === 'widget') visit(n.component);
		if (n.type === 'bookmark_collection') n.properties.items.forEach(visit);
	};
	visit(copy);
	return copy as T;
}

export function countType(doc: HomepageConfig, type: ComponentType): number {
	let n = 0;
	const visit = (node: Section | AnyNode) => {
		if (node.type === type) n++;
		if (node.type === 'shortcut_group' || node.type === 'content')
			(node.components as AnyNode[]).forEach(visit);
		if (node.type === 'widget') visit(node.component);
		if (node.type === 'bookmark_collection') node.properties.items.forEach(visit);
	};
	doc.sections.forEach(visit);
	return n;
}

export function countComponents(doc: HomepageConfig): number {
	let n = 0;
	const visit = (node: Section | AnyNode) => {
		if (!isSection(node)) n++;
		if (node.type === 'shortcut_group' || node.type === 'content')
			(node.components as AnyNode[]).forEach(visit);
		if (node.type === 'widget') visit(node.component);
		if (node.type === 'bookmark_collection') node.properties.items.forEach(visit);
	};
	doc.sections.forEach(visit);
	return n;
}

export function nodeLabel(node: Section | AnyNode): string {
	switch (node.type) {
		case 'shortcut':
			return node.properties.title || 'Shortcut';
		case 'shortcut_group':
			return node.title || 'Shortcut group';
		case 'content':
			return node.title || 'Content section';
		case 'widget':
			return node.title || nodeLabel(node.component);
		case 'custom_html':
			return node.properties.title || 'Custom HTML';
		case 'bookmark_collection':
			return node.properties.title || 'Bookmarks';
		default:
			return node.type.replace('_', ' ').replace(/^./, (c) => c.toUpperCase());
	}
}

/** Maps a JSON Pointer from a validation error (e.g. /sections/2/components/0/properties/url) to the deepest node id. */
export function nodeIdAtPointer(doc: HomepageConfig, pointer: string): string | null {
	const parts = pointer.split('/').filter(Boolean);
	let current: unknown = doc;
	let lastId: string | null = null;
	for (const part of parts) {
		if (current === null || typeof current !== 'object') break;
		current = (current as Record<string, unknown>)[part];
		const id = (current as { id?: unknown } | undefined)?.id;
		if (typeof id === 'string') lastId = id;
	}
	return lastId;
}

/** All containers a node could be moved into (for the inspector's "Move to" control). */
export function moveTargets(doc: HomepageConfig, id: string): { id: ParentId; label: string }[] {
	const node = getNode(doc, id);
	if (!node) return [];
	const out: { id: ParentId; label: string }[] = [];
	const section = isSection(node);
	if (!section || node.type === 'widget')
		out.push({ id: PAGE, label: 'Page (as its own section)' });
	if (section && node.type !== 'widget') return out;
	for (const s of doc.sections) {
		if (s.type === 'shortcut_group' && node.type === 'shortcut')
			out.push({ id: s.id, label: nodeLabel(s) });
		if (s.type === 'content') {
			out.push({ id: s.id, label: nodeLabel(s) });
			if (node.type === 'shortcut')
				for (const c of s.components)
					if (c.type === 'bookmark_collection')
						out.push({ id: c.id, label: `${nodeLabel(c)} (in ${nodeLabel(s)})` });
		}
		if (
			s.type === 'widget' &&
			s.component.type === 'bookmark_collection' &&
			node.type === 'shortcut'
		)
			out.push({ id: s.component.id, label: nodeLabel(s.component) });
	}
	return out;
}
