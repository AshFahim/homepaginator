<script lang="ts">
	import HomepageRenderer from '#lib/renderer/HomepageRenderer.svelte';
	import type { RenderContext } from '#lib/widgets/context.ts';
	import type { NodeWrappers } from '#lib/renderer/types.ts';
	import { VIEWPORT_WIDTH, type EditorState } from '../editor-state.svelte.ts';
	import {
		canvasZoneHandlers,
		isShadow,
		zone,
		zoneTypeFor,
		type DndItem,
		type PendingInsert
	} from '../dnd.ts';
	import { nodeLabel, PAGE, type AnyNode } from '../doc.ts';
	import { TYPE_LABELS } from '../registry.ts';
	import Copy from '@lucide/svelte/icons/copy';
	import Trash from '@lucide/svelte/icons/trash-2';
	import GripVertical from '@lucide/svelte/icons/grip-vertical';
	import type { Section } from '#lib/schemas/config.ts';

	interface Props {
		editor: EditorState;
		context: RenderContext;
		onNeedsAsset: (p: PendingInsert) => void;
	}
	let { editor, context, onNeedsAsset }: Props = $props();

	const width = $derived(VIEWPORT_WIDTH[editor.viewport]);
	let available = $state(0);
	/** Scale the viewport down (CSS zoom keeps its layout width, so container queries see
	 * the real device width) when the canvas is narrower than the chosen device. */
	const zoom = $derived(available && available < width ? Math.max(0.35, available / width) : 1);

	function onkeydownFrame(e: KeyboardEvent, id: string) {
		if (e.key === 'Enter' && e.target === e.currentTarget) editor.select(id);
	}

	function chipLabel(node: Section | AnyNode) {
		if (node.type === 'widget')
			return `Widget · ${TYPE_LABELS[node.component.type] ?? node.component.type}`;
		return `${TYPE_LABELS[node.type] ?? node.type}${'title' in node && node.title ? ` · ${node.title}` : ''}`;
	}
</script>

{#snippet frameActions(id: string)}
	<span class="ed-actions">
		<button
			type="button"
			class="ed-action"
			aria-label="Duplicate {editor.describe(id)}"
			onclick={(e) => (
				e.stopPropagation(),
				editor.dispatch({ kind: 'duplicate', id }, { label: 'Duplicate' })
			)}
		>
			<Copy size={14} />
		</button>
		<button
			type="button"
			class="ed-action"
			aria-label="Delete {editor.describe(id)}"
			onclick={(e) => (
				e.stopPropagation(),
				editor.dispatch({ kind: 'delete', id }, { label: 'Delete' })
			)}
		>
			<Trash size={14} />
		</button>
	</span>
{/snippet}

{#snippet sectionWrapper({
	section,
	children
}: Parameters<NonNullable<NodeWrappers['section']>>[0])}
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div
		class={[
			'ed-frame ed-section',
			{ selected: editor.selectedId === section.id, shadow: isShadow(section) }
		]}
		data-node-id={section.id}
		onclick={(e) => {
			e.stopPropagation();
			editor.select(section.id);
		}}
		onfocusin={(e) => {
			if (
				(e.target as HTMLElement).classList.contains('hp-section-slot') ||
				e.target === e.currentTarget
			)
				editor.select(section.id);
		}}
	>
		<span class="ed-chip"><GripVertical size={12} aria-hidden="true" />{chipLabel(section)}</span>
		{#if editor.selectedId === section.id && !editor.dragging}{@render frameActions(
				section.id
			)}{/if}
		{@render children()}
	</div>
{/snippet}

{#snippet componentWrapper({
	node,
	children
}: Parameters<NonNullable<NodeWrappers['component']>>[0])}
	<!-- Clicks select; keyboard users select by focusing the (library-managed, focusable) drag item. -->
	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
	<div
		class={['ed-frame ed-node', { selected: editor.selectedId === node.id }]}
		data-node-id={node.id}
		role="group"
		aria-label="{TYPE_LABELS[node.type] ?? node.type}: {nodeLabel(node)}{editor.selectedId ===
		node.id
			? ' (selected)'
			: ''}"
		onclick={(e) => {
			e.stopPropagation();
			editor.select(node.id);
		}}
		onkeydown={(e) => onkeydownFrame(e, node.id)}
		onfocusin={() => editor.select(node.id)}
	>
		<span class="ed-chip ed-chip-node">{nodeLabel(node)}</span>
		{#if editor.selectedId === node.id && !editor.dragging}{@render frameActions(node.id)}{/if}
		<div class="ed-content" inert>{@render children()}</div>
	</div>
{/snippet}

{#snippet listWrapper({
	parentId,
	kind,
	items,
	children,
	className,
	style
}: Parameters<NonNullable<NodeWrappers['list']>>[0])}
	{const handlers = $derived(canvasZoneHandlers(editor, parentId, onNeedsAsset))}
	<div
		class={[
			className,
			'ed-zone',
			{ 'is-empty': items.length === 0, 'page-zone': parentId === PAGE }
		]}
		{style}
		data-zone={parentId}
		data-empty-label={kind === 'shortcut_group'
			? 'Drop shortcuts here'
			: kind === 'page'
				? 'Drag a section or widget here, or pick one from the library'
				: 'Drop widgets here'}
		aria-label={kind === 'page' ? 'Homepage sections' : `Items in ${editor.describe(parentId)}`}
		{@attach zone(() => ({
			items: items as DndItem[],
			type: zoneTypeFor(kind),
			label: parentId,
			disabled: editor.previewMode
		}))}
		onconsider={handlers.consider}
		onfinalize={handlers.finalize}
	>
		{@render children()}
	</div>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="ed-canvas-scroll" onclick={() => editor.select(null)}>
	<div class="ed-measure" bind:clientWidth={available}></div>
	<div
		class={['ed-viewport', editor.viewport]}
		style:width="{width}px"
		style:zoom={zoom === 1 ? undefined : zoom}
	>
		<HomepageRenderer
			config={editor.viewDoc}
			{context}
			fill={false}
			wrappers={editor.previewMode
				? undefined
				: { section: sectionWrapper, component: componentWrapper, list: listWrapper }}
		/>
	</div>
</div>

<style>
	.ed-canvas-scroll {
		height: 100%;
		overflow: auto;
		padding: 1.5rem;
		background:
			radial-gradient(
					circle at 1px 1px,
					color-mix(in oklch, var(--foreground) 9%, transparent) 1px,
					transparent 0
				)
				0 0 / 18px 18px,
			var(--muted);
	}
	.ed-measure {
		width: 100%;
		height: 0;
	}
	.ed-viewport {
		display: flex;
		flex-direction: column;
		margin: 0 auto;
		min-height: calc(100% - 0.5rem);
		border-radius: 14px;
		overflow: hidden;
		box-shadow:
			0 0 0 1px color-mix(in oklch, var(--foreground) 10%, transparent),
			0 12px 40px -12px rgb(0 0 0 / 0.35);
		transition: width 200ms ease;
	}
	.ed-viewport :global(.hp-root) {
		flex: 1;
	}
	.ed-viewport.mobile,
	.ed-viewport.tablet {
		border-radius: 22px;
	}
	:global(.ed-frame) {
		position: relative;
		border-radius: calc(var(--hp-radius, 12px) + 4px);
		outline: 1px dashed transparent;
		outline-offset: 4px;
		transition: outline-color 120ms ease;
		cursor: pointer;
	}
	:global(.ed-frame:hover) {
		outline-color: color-mix(in srgb, var(--hp-accent, #7c9cff) 55%, transparent);
	}
	:global(.ed-frame.selected) {
		outline: 2px solid var(--hp-accent, #7c9cff);
	}
	:global(.ed-section) {
		padding-top: 1.35rem;
		outline-offset: 6px;
	}
	:global(.ed-chip) {
		position: absolute;
		top: 0;
		left: 0;
		display: inline-flex;
		align-items: center;
		gap: 2px;
		max-width: 70%;
		padding: 0 6px;
		height: 1.1rem;
		border-radius: 6px;
		font:
			500 11px/1.1rem ui-sans-serif,
			system-ui,
			sans-serif;
		color: var(--hp-muted, #999);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		pointer-events: none;
	}
	:global(.ed-chip-node) {
		top: -1.5rem;
		opacity: 0;
		background: var(--hp-accent, #7c9cff);
		color: #0b0c10;
		z-index: 2;
	}
	:global(.ed-node.selected > .ed-chip-node),
	:global(.ed-node:hover > .ed-chip-node) {
		opacity: 1;
	}
	:global(.ed-actions) {
		position: absolute;
		top: -0.9rem;
		right: -0.4rem;
		z-index: 3;
		display: flex;
		gap: 2px;
		padding: 2px;
		border-radius: 8px;
		background: var(--popover);
		box-shadow: 0 2px 8px rgb(0 0 0 / 0.25);
	}
	:global(.ed-section > .ed-actions) {
		top: -0.4rem;
	}
	:global(.ed-action) {
		display: grid;
		place-items: center;
		width: 1.6rem;
		height: 1.6rem;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--popover-foreground);
		cursor: pointer;
	}
	:global(.ed-action:hover),
	:global(.ed-action:focus-visible) {
		background: var(--muted);
		outline: none;
	}
	:global(.ed-content) {
		pointer-events: none;
	}
	:global(.ed-zone) {
		min-height: 3rem;
		border-radius: 12px;
		transition: background-color 120ms ease;
	}
	:global(.ed-zone.is-empty) {
		display: grid !important;
		place-items: center;
		min-height: 5.5rem;
		border: 1.5px dashed color-mix(in srgb, var(--hp-text, #fff) 25%, transparent);
	}
	:global(.ed-zone.is-empty::after) {
		content: attr(data-empty-label);
		font:
			13px ui-sans-serif,
			system-ui,
			sans-serif;
		color: var(--hp-muted, #999);
		padding: 0 1rem;
		text-align: center;
	}
	:global(.ed-zone.page-zone.is-empty) {
		min-height: 16rem;
	}
	:global(.ed-drop-target) {
		background: color-mix(in srgb, var(--hp-accent, #7c9cff) 9%, transparent);
	}
	:global([data-is-dnd-shadow-item-internal]) {
		position: relative;
	}
	:global([data-is-dnd-shadow-item-internal]::after) {
		content: '';
		visibility: visible;
		position: absolute;
		inset: 0;
		min-height: 2.5rem;
		border-radius: calc(var(--hp-radius, 12px) + 2px);
		border: 2px dashed var(--hp-accent, #7c9cff);
		background: color-mix(in srgb, var(--hp-accent, #7c9cff) 12%, transparent);
	}
	@media (prefers-reduced-motion: reduce) {
		.ed-viewport,
		:global(.ed-frame) {
			transition: none;
		}
	}
</style>
