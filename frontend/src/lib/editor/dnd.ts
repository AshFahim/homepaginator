/**
 * Drag-and-drop adapter. svelte-dnd-action is imported ONLY here. Library item arrays are
 * transient preview state (EditorState.dndOverrides); a drop becomes exactly one command.
 */
import {
	dndzone,
	SHADOW_ITEM_MARKER_PROPERTY_NAME,
	SHADOW_PLACEHOLDER_ITEM_ID,
	TRIGGERS,
	type DndEvent
} from 'svelte-dnd-action';
import { fromAction } from 'svelte/attachments';
import type { Section } from '#lib/schemas/config.ts';
import { isSection, PAGE, type AnyNode, type ParentId, withFreshIds } from './doc.ts';
import type { EditorState } from './editor-state.svelte.ts';
import { PLACEHOLDER_ASSET } from './registry.ts';

export type ZoneType = 'block' | 'shortcut';
export type DndItem = (Section | AnyNode) & {
	__palette?: string;
	[SHADOW_ITEM_MARKER_PROPERTY_NAME]?: boolean;
};

export const FLIP_MS = 150;

export function zoneTypeFor(
	kind: 'page' | 'shortcut_group' | 'content' | 'bookmark_collection'
): ZoneType {
	return kind === 'shortcut_group' || kind === 'bookmark_collection' ? 'shortcut' : 'block';
}

export function isShadow(item: {
	id: string;
	[SHADOW_ITEM_MARKER_PROPERTY_NAME]?: boolean;
}): boolean {
	return !!item[SHADOW_ITEM_MARKER_PROPERTY_NAME] || item.id === SHADOW_PLACEHOLDER_ITEM_ID;
}

const reducedMotion = () =>
	typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Attachment that turns an element into a drop zone for `parentId`. */
export function zone(
	getOptions: () => { items: DndItem[]; type: ZoneType; disabled?: boolean; label: string }
) {
	return fromAction(dndzone, () => {
		const o = getOptions();
		return {
			items: o.items,
			type: o.type,
			flipDurationMs: reducedMotion() ? 0 : FLIP_MS,
			dragDisabled: o.disabled ?? false,
			dropFromOthersDisabled: o.disabled ?? false,
			dropTargetStyle: {},
			dropTargetClasses: ['ed-drop-target'],
			centreDraggedOnCursor: o.type === 'block',
			zoneTabIndex: -1,
			autoAriaDisabled: false,
			delayTouchStart: true
		};
	});
}

export interface DropHandlers {
	consider: (e: CustomEvent<DndEvent<DndItem>>) => void;
	finalize: (e: CustomEvent<DndEvent<DndItem>>) => void;
}

export interface PendingInsert {
	node: AnyNode;
	parentId: ParentId;
	index: number;
}

/** Handlers for a canvas zone. `onNeedsAsset` defers inserting images until one is picked. */
export function canvasZoneHandlers(
	state: EditorState,
	parentId: ParentId,
	onNeedsAsset: (p: PendingInsert) => void
): DropHandlers {
	const clear = () => {
		const next = { ...state.dndOverrides };
		delete next[parentId];
		state.dndOverrides = next;
		if (!Object.keys(next).length) state.dragging = false;
	};
	return {
		consider(e) {
			state.dragging = true;
			state.dndOverrides = { ...state.dndOverrides, [parentId]: e.detail.items };
		},
		finalize(e) {
			const { items, info } = e.detail;
			const index = items.findIndex((i) => i.id === info.id);
			const dropped = index >= 0 ? items[index] : null;
			clear();
			if (!dropped || info.trigger !== TRIGGERS.DROPPED_INTO_ZONE) return;
			if (dropped.__palette) {
				const { __palette: _p, [SHADOW_ITEM_MARKER_PROPERTY_NAME]: _s, ...node } = dropped;
				const fresh = withFreshIds(node);
				if (
					!isSection(fresh) &&
					fresh.type === 'image' &&
					fresh.properties.asset_id === PLACEHOLDER_ASSET
				) {
					onNeedsAsset({ node: fresh, parentId, index });
					return;
				}
				if (
					state.dispatch(
						{ kind: 'insert', node: fresh, parentId, index },
						{ label: 'Add component' }
					)
				) {
					state.announce(`Added ${state.describe(state.selectedId ?? fresh.id)}`);
				}
				return;
			}
			const before = state.doc;
			if (
				state.dispatch(
					{ kind: 'move', id: info.id, toParentId: parentId, toIndex: index },
					{ label: 'Move' }
				)
			) {
				if (state.doc !== before) {
					const where = parentId === PAGE ? 'the page' : state.describe(parentId);
					state.announce(`Moved ${state.describe(info.id)} to ${where}, position ${index + 1}`);
				}
			}
		}
	};
}
