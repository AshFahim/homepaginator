/**
 * Editor-only metadata: palette entries, default nodes and inspector field descriptors.
 * Lives outside #lib/widgets so it never ships to public visitors.
 */
import type { Component as SvelteComponent } from 'svelte';
import type { ComponentType, Section } from '#lib/schemas/config.ts';
import { newId, type AnyNode } from './doc.ts';
import Link from '@lucide/svelte/icons/link';
import Search from '@lucide/svelte/icons/search';
import Clock from '@lucide/svelte/icons/clock';
import Calendar from '@lucide/svelte/icons/calendar';
import CloudSun from '@lucide/svelte/icons/cloud-sun';
import Type from '@lucide/svelte/icons/type';
import ImageIcon from '@lucide/svelte/icons/image';
import Minus from '@lucide/svelte/icons/minus';
import MoveVertical from '@lucide/svelte/icons/move-vertical';
import Bookmark from '@lucide/svelte/icons/bookmark';
import Code from '@lucide/svelte/icons/code';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import Columns from '@lucide/svelte/icons/columns-3';

export type FieldDescriptor =
	| {
			kind: 'text';
			key: string;
			label: string;
			max: number;
			placeholder?: string;
			required?: boolean;
			multiline?: boolean;
	  }
	| { kind: 'url'; key: string; label: string }
	| { kind: 'color'; key: string; label: string; optional?: boolean }
	| {
			kind: 'number';
			key: string;
			label: string;
			min: number;
			max: number;
			step?: number;
			unit?: string;
			optional?: boolean;
	  }
	| {
			kind: 'select';
			key: string;
			label: string;
			options: { value: string; label: string }[];
			optional?: boolean;
	  }
	| { kind: 'toggle'; key: string; label: string; hint?: string }
	| { kind: 'icon'; key: string; label: string }
	| { kind: 'timezone'; key: string; label: string }
	| { kind: 'asset'; key: string; label: string }
	| { kind: 'blocks'; key: string; label: string }
	| { kind: 'location'; key: string; label: string }
	| { kind: 'typography'; key: string; label: string }
	| { kind: 'code'; key: string; label: string };

export interface PaletteEntry {
	id: string;
	label: string;
	description: string;
	icon: SvelteComponent;
	category: 'layout' | 'widgets' | 'links' | 'advanced';
	/** 'section' entries are page-level; 'component' entries can also go into content sections. */
	kind: 'section' | 'component' | 'shortcut';
	type: ComponentType | 'shortcut_group' | 'content';
	create: () => Section | AnyNode;
}

const align = {
	kind: 'select',
	key: 'align',
	label: 'Alignment',
	optional: true,
	options: [
		{ value: 'start', label: 'Start' },
		{ value: 'center', label: 'Center' },
		{ value: 'end', label: 'End' }
	]
} as const satisfies FieldDescriptor;

export const FIELDS: Record<ComponentType, FieldDescriptor[]> = {
	shortcut: [
		{ kind: 'text', key: 'title', label: 'Title', max: 80, required: true },
		{ kind: 'url', key: 'url', label: 'URL' },
		{ kind: 'icon', key: 'icon', label: 'Icon' },
		{ kind: 'text', key: 'description', label: 'Description', max: 200 },
		{ kind: 'toggle', key: 'open_in_new_tab', label: 'Open in new tab' },
		{ kind: 'color', key: 'background', label: 'Tile background', optional: true },
		{ kind: 'color', key: 'icon_color', label: 'Icon color', optional: true }
	],
	search: [
		{
			kind: 'select',
			key: 'provider',
			label: 'Search engine',
			options: [
				{ value: 'google', label: 'Google' },
				{ value: 'bing', label: 'Bing' },
				{ value: 'duckduckgo', label: 'DuckDuckGo' },
				{ value: 'brave', label: 'Brave Search' }
			]
		},
		{ kind: 'text', key: 'placeholder', label: 'Placeholder', max: 80 },
		{
			kind: 'toggle',
			key: 'autofocus',
			label: 'Focus on page load',
			hint: 'Start typing immediately when the page opens.'
		}
	],
	clock: [
		{
			kind: 'select',
			key: 'format',
			label: 'Format',
			options: [
				{ value: '24h', label: '24-hour' },
				{ value: '12h', label: '12-hour' }
			]
		},
		{ kind: 'toggle', key: 'show_seconds', label: 'Show seconds' },
		{ kind: 'timezone', key: 'timezone', label: 'Time zone' },
		align,
		{ kind: 'typography', key: 'typography', label: 'Typography' }
	],
	date: [
		{
			kind: 'select',
			key: 'format',
			label: 'Format',
			options: [
				{ value: 'full', label: 'Full (Monday, 1 January 2027)' },
				{ value: 'long', label: 'Long (1 January 2027)' },
				{ value: 'medium', label: 'Medium (1 Jan 2027)' },
				{ value: 'short', label: 'Short (01/01/2027)' }
			]
		},
		{ kind: 'text', key: 'locale', label: 'Locale', max: 35, placeholder: 'e.g. en-US' },
		{ kind: 'timezone', key: 'timezone', label: 'Time zone' },
		align,
		{ kind: 'typography', key: 'typography', label: 'Typography' }
	],
	weather: [
		{ kind: 'location', key: 'location', label: 'Location' },
		{
			kind: 'select',
			key: 'units',
			label: 'Units',
			options: [
				{ value: 'metric', label: 'Celsius' },
				{ value: 'imperial', label: 'Fahrenheit' }
			]
		},
		{ kind: 'toggle', key: 'show_forecast', label: 'Show 3-day forecast' }
	],
	text: [
		{ kind: 'blocks', key: 'blocks', label: 'Text' },
		align,
		{ kind: 'typography', key: 'typography', label: 'Typography' }
	],
	image: [
		{ kind: 'asset', key: 'asset_id', label: 'Image' },
		{ kind: 'text', key: 'alt', label: 'Alt text', max: 200 },
		{
			kind: 'toggle',
			key: 'decorative',
			label: 'Decorative image',
			hint: 'Hidden from screen readers.'
		},
		{
			kind: 'select',
			key: 'fit',
			label: 'Fit',
			options: [
				{ value: 'cover', label: 'Cover' },
				{ value: 'contain', label: 'Contain' }
			]
		},
		{ kind: 'number', key: 'radius', label: 'Corner radius', min: 0, max: 32, unit: 'px' },
		{
			kind: 'number',
			key: 'max_height',
			label: 'Max height',
			min: 40,
			max: 1200,
			unit: 'px',
			optional: true
		},
		align
	],
	divider: [
		{
			kind: 'select',
			key: 'style',
			label: 'Style',
			options: [
				{ value: 'solid', label: 'Solid' },
				{ value: 'dashed', label: 'Dashed' },
				{ value: 'dotted', label: 'Dotted' }
			]
		},
		{ kind: 'number', key: 'thickness', label: 'Thickness', min: 1, max: 4, unit: 'px' }
	],
	spacer: [{ kind: 'number', key: 'height', label: 'Height', min: 4, max: 240, unit: 'px' }],
	bookmark_collection: [
		{ kind: 'text', key: 'title', label: 'Title', max: 80 },
		{
			kind: 'select',
			key: 'layout',
			label: 'Layout',
			options: [
				{ value: 'list', label: 'List' },
				{ value: 'grid', label: 'Grid' }
			]
		}
	],
	custom_html: [
		{ kind: 'text', key: 'title', label: 'Title (for screen readers)', max: 100, required: true },
		{ kind: 'number', key: 'height', label: 'Height', min: 40, max: 2000, unit: 'px' },
		{ kind: 'code', key: 'html', label: 'HTML & CSS' }
	]
};

export function defaultComponent(type: ComponentType): AnyNode {
	const id = newId(type);
	switch (type) {
		case 'shortcut':
			return {
				id,
				type,
				properties: {
					title: 'New link',
					url: 'https://example.com/',
					icon: { kind: 'lucide', name: 'globe' },
					open_in_new_tab: false
				}
			};
		case 'search':
			return {
				id,
				type,
				properties: { provider: 'duckduckgo', placeholder: 'Search the web', autofocus: false }
			};
		case 'clock':
			return {
				id,
				type,
				properties: {
					format: '24h',
					show_seconds: false,
					align: 'center',
					typography: { size: 56, weight: 600 }
				}
			};
		case 'date':
			return { id, type, properties: { format: 'full', align: 'center' } };
		case 'weather':
			return {
				id,
				type,
				properties: {
					location: { name: 'London', latitude: 51.51, longitude: -0.13 },
					units: 'metric',
					show_forecast: false
				}
			};
		case 'text':
			return {
				id,
				type,
				properties: {
					blocks: [
						{ kind: 'heading', level: 2, text: 'Heading' },
						{ kind: 'paragraph', text: 'Write something here.' }
					]
				}
			};
		case 'image':
			// Placeholder id; the inspector asks the user to upload/pick an image before saving.
			return {
				id,
				type,
				properties: {
					asset_id: '00000000-0000-0000-0000-000000000000',
					alt: '',
					decorative: false,
					fit: 'cover',
					radius: 12
				}
			};
		case 'divider':
			return { id, type, properties: { style: 'solid', thickness: 1 } };
		case 'spacer':
			return { id, type, properties: { height: 32 } };
		case 'bookmark_collection':
			return { id, type, properties: { title: 'Bookmarks', layout: 'list', items: [] } };
		case 'custom_html':
			return {
				id,
				type,
				properties: {
					title: 'Custom block',
					height: 160,
					html: '<div class="card">\n  <h2>Hello!</h2>\n  <p>Edit this HTML and CSS.</p>\n</div>',
					css: '.card {\n  padding: 16px;\n  border-radius: 12px;\n  background: #ffffff10;\n}'
				}
			};
	}
}

export const PALETTE: PaletteEntry[] = [
	{
		id: 'shortcut_group',
		label: 'Shortcut group',
		description: 'A grid of links',
		icon: LayoutGrid,
		category: 'layout',
		kind: 'section',
		type: 'shortcut_group',
		create: () => ({
			id: newId('section'),
			type: 'shortcut_group',
			title: 'New group',
			layout: {
				type: 'grid',
				columns: 4,
				gap: 14,
				responsive: { tablet: { columns: 3 }, mobile: { columns: 2 } }
			},
			components: []
		})
	},
	{
		id: 'content',
		label: 'Content section',
		description: 'Columns of widgets',
		icon: Columns,
		category: 'layout',
		kind: 'section',
		type: 'content',
		create: () => ({
			id: newId('section'),
			type: 'content',
			layout: { type: 'grid', columns: 2, gap: 16, responsive: { mobile: { columns: 1 } } },
			components: []
		})
	},
	{
		id: 'shortcut',
		label: 'Shortcut',
		description: 'A single link',
		icon: Link,
		category: 'links',
		kind: 'shortcut',
		type: 'shortcut',
		create: () => defaultComponent('shortcut')
	},
	{
		id: 'bookmark_collection',
		label: 'Bookmarks',
		description: 'A list of links',
		icon: Bookmark,
		category: 'widgets',
		kind: 'component',
		type: 'bookmark_collection',
		create: () => defaultComponent('bookmark_collection')
	},
	{
		id: 'search',
		label: 'Search bar',
		description: 'Search the web',
		icon: Search,
		category: 'widgets',
		kind: 'component',
		type: 'search',
		create: () => defaultComponent('search')
	},
	{
		id: 'clock',
		label: 'Clock',
		description: 'Current time',
		icon: Clock,
		category: 'widgets',
		kind: 'component',
		type: 'clock',
		create: () => defaultComponent('clock')
	},
	{
		id: 'date',
		label: 'Date',
		description: "Today's date",
		icon: Calendar,
		category: 'widgets',
		kind: 'component',
		type: 'date',
		create: () => defaultComponent('date')
	},
	{
		id: 'weather',
		label: 'Weather',
		description: 'Local forecast',
		icon: CloudSun,
		category: 'widgets',
		kind: 'component',
		type: 'weather',
		create: () => defaultComponent('weather')
	},
	{
		id: 'text',
		label: 'Text',
		description: 'Headings and paragraphs',
		icon: Type,
		category: 'widgets',
		kind: 'component',
		type: 'text',
		create: () => defaultComponent('text')
	},
	{
		id: 'image',
		label: 'Image',
		description: 'Upload a picture',
		icon: ImageIcon,
		category: 'widgets',
		kind: 'component',
		type: 'image',
		create: () => defaultComponent('image')
	},
	{
		id: 'divider',
		label: 'Divider',
		description: 'Horizontal line',
		icon: Minus,
		category: 'widgets',
		kind: 'component',
		type: 'divider',
		create: () => defaultComponent('divider')
	},
	{
		id: 'spacer',
		label: 'Spacer',
		description: 'Empty space',
		icon: MoveVertical,
		category: 'widgets',
		kind: 'component',
		type: 'spacer',
		create: () => defaultComponent('spacer')
	},
	{
		id: 'custom_html',
		label: 'Custom HTML',
		description: 'Sandboxed HTML & CSS',
		icon: Code,
		category: 'advanced',
		kind: 'component',
		type: 'custom_html',
		create: () => defaultComponent('custom_html')
	}
];

export const TYPE_LABELS: Record<string, string> = Object.fromEntries(
	PALETTE.map((p) => [p.type, p.label])
);
TYPE_LABELS.widget = 'Widget';

export const PLACEHOLDER_ASSET = '00000000-0000-0000-0000-000000000000';
