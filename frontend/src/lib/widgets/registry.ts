/**
 * Component registry (renderer-safe). Editor-only metadata (palette labels, inspector
 * fields) lives in #lib/editor/registry.ts so it never ships to public visitors.
 */
import type { Component as SvelteComponent } from 'svelte';
import type { ComponentType } from '#lib/schemas/config.ts';
import Shortcut from './components/Shortcut.svelte';
import Search from './components/Search.svelte';
import Clock from './components/Clock.svelte';
import DateWidget from './components/DateWidget.svelte';
import Weather from './components/Weather.svelte';
import TextBlock from './components/TextBlock.svelte';
import ImageWidget from './components/ImageWidget.svelte';
import Divider from './components/Divider.svelte';
import Spacer from './components/Spacer.svelte';
import BookmarkCollection from './components/BookmarkCollection.svelte';
import CustomHtml from './components/CustomHtml.svelte';

export type ParentKind = 'shortcut_group' | 'content' | 'widget' | 'bookmark_collection';

export interface ComponentDefinition {
	type: ComponentType;
	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	component: SvelteComponent<any>;
	allowedParents: readonly ParentKind[];
	resizable: false | { minColSpan: number; maxColSpan: number };
	maxPerPage?: number;
	/** Widgets that are decorative render nothing when they fail; others show a notice. */
	decorative?: boolean;
}

const any: readonly ParentKind[] = ['content', 'widget'];

export const REGISTRY: Record<ComponentType, ComponentDefinition> = {
	shortcut: {
		type: 'shortcut',
		component: Shortcut,
		allowedParents: ['shortcut_group', 'content', 'bookmark_collection'],
		resizable: { minColSpan: 1, maxColSpan: 4 }
	},
	search: {
		type: 'search',
		component: Search,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 },
		maxPerPage: 3
	},
	clock: {
		type: 'clock',
		component: Clock,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	date: {
		type: 'date',
		component: DateWidget,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	weather: {
		type: 'weather',
		component: Weather,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	text: {
		type: 'text',
		component: TextBlock,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	image: {
		type: 'image',
		component: ImageWidget,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	divider: {
		type: 'divider',
		component: Divider,
		allowedParents: any,
		resizable: false,
		decorative: true
	},
	spacer: {
		type: 'spacer',
		component: Spacer,
		allowedParents: any,
		resizable: false,
		decorative: true
	},
	bookmark_collection: {
		type: 'bookmark_collection',
		component: BookmarkCollection,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 }
	},
	custom_html: {
		type: 'custom_html',
		component: CustomHtml,
		allowedParents: any,
		resizable: { minColSpan: 1, maxColSpan: 12 },
		maxPerPage: 10
	}
};

export function canPlace(type: ComponentType, parent: ParentKind): boolean {
	return REGISTRY[type]?.allowedParents.includes(parent) ?? false;
}
