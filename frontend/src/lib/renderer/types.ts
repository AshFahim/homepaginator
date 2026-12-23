import type { Snippet } from 'svelte';
import type { Component, Section, ShortcutComponent } from '#lib/schemas/config.ts';

/**
 * Optional wrappers the editor passes in to add selection/drag chrome around nodes.
 * The renderer itself never imports editor code.
 */
export interface NodeWrappers {
	section?: Snippet<[{ section: Section; index: number; children: Snippet }]>;
	component?: Snippet<
		[{ node: Component | ShortcutComponent; parentId: string; index: number; children: Snippet }]
	>;
	/** Renders a list container (lets the editor attach drop zones). */
	list?: Snippet<
		[
			{
				parentId: string;
				kind: 'shortcut_group' | 'content' | 'page';
				items: { id: string }[];
				children: Snippet;
				className: string;
				style: string;
			}
		]
	>;
	emptySection?: Snippet<[{ section: Section }]>;
}
