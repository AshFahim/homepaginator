/** Where a click/Enter in the component library inserts a new node (no drag needed). */
import type { HomepageConfig, Section } from '#lib/schemas/config.ts';
import { getNode, isSection, PAGE, parentOf, type AnyNode, type ParentId } from './doc.ts';

export function insertionTarget(
	doc: HomepageConfig,
	selectedId: string | null,
	node: Section | AnyNode
): { parentId: ParentId; index: number } {
	const pageIndexAfter = (id: string | null) => {
		if (!id) return doc.sections.length;
		let cur: string | null = id;
		// Walk up to the top-level section containing the selection.
		for (let i = 0; i < 4 && cur; i++) {
			const p = parentOf(doc, cur);
			if (!p) break;
			if (p.parentId === PAGE) return p.index + 1;
			cur = p.parentId;
		}
		return doc.sections.length;
	};
	if (isSection(node)) return { parentId: PAGE, index: pageIndexAfter(selectedId) };

	const selected = selectedId ? getNode(doc, selectedId) : null;
	if (node.type === 'shortcut') {
		if (
			selected &&
			(selected.type === 'shortcut_group' || selected.type === 'bookmark_collection')
		) {
			const len =
				selected.type === 'shortcut_group'
					? selected.components.length
					: selected.properties.items.length;
			return { parentId: selected.id, index: len };
		}
		if (selected?.type === 'shortcut' && selectedId) {
			const p = parentOf(doc, selectedId);
			if (p) return { parentId: p.parentId, index: p.index + 1 };
		}
		const firstGroup = doc.sections.find((s) => s.type === 'shortcut_group');
		if (firstGroup && firstGroup.type === 'shortcut_group')
			return { parentId: firstGroup.id, index: firstGroup.components.length };
		return { parentId: PAGE, index: pageIndexAfter(selectedId) };
	}
	if (selected?.type === 'content')
		return { parentId: selected.id, index: selected.components.length };
	if (selected && selectedId && !isSection(selected)) {
		const p = parentOf(doc, selectedId);
		const parent = p && p.parentId !== PAGE ? getNode(doc, p.parentId) : null;
		if (p && parent?.type === 'content') return { parentId: p.parentId, index: p.index + 1 };
	}
	return { parentId: PAGE, index: pageIndexAfter(selectedId) };
}
