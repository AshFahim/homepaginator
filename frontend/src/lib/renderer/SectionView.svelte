<script lang="ts">
	import type { Section } from '#lib/schemas/config.ts';
	import { safeColor, styleString } from '#lib/themes/theme.ts';
	import ComponentHost from './ComponentHost.svelte';
	import Shortcut from '#lib/widgets/components/Shortcut.svelte';
	import { gridVars, resolveGrid, spanVars, visibilityClasses } from './layout.ts';
	import type { NodeWrappers } from './types.ts';

	interface Props {
		section: Section;
		index: number;
		wrappers?: NodeWrappers;
	}
	let { section, index, wrappers }: Props = $props();

	const grid = $derived(
		section.type === 'widget' ? null : resolveGrid(section.layout, section.type)
	);
	const layoutKind = $derived(section.type === 'widget' ? 'widget' : section.layout.type);
	const sectionStyle = $derived.by(() => {
		const s = section.style;
		const vars: Record<string, string> = grid ? gridVars(grid) : {};
		if (s) {
			vars['--section-pad'] = `${Math.min(96, Math.max(0, s.padding ?? 0))}px`;
			vars['--section-radius'] = `${Math.min(32, Math.max(0, s.radius ?? 0))}px`;
			if (s.background) vars['--section-bg'] = safeColor(s.background, 'transparent');
		}
		return styleString(vars);
	});
	const items = $derived(section.type === 'widget' ? [] : section.components);
	const headingId = $derived(`h-${section.id}`);
</script>

{#snippet body()}
	<section
		class={[
			'hp-section',
			visibilityClasses(section.visibility),
			{ styled: !!section.style, bordered: section.style?.border }
		]}
		style={sectionStyle}
		aria-labelledby={section.title ? headingId : undefined}
		data-section-type={section.type}
	>
		{#if section.title}
			<h2 class="hp-section-title" id={headingId}>{section.title}</h2>
		{/if}
		{#if section.type === 'widget'}
			{#if wrappers?.component}
				{@render wrappers.component({
					node: section.component,
					parentId: section.id,
					index: 0,
					children: widgetChild
				})}
			{:else}
				<ComponentHost node={section.component} />
			{/if}
		{:else}
			{#snippet listItems()}
				{#each items as node, i (node.id)}
					{#snippet child()}
						{#if node.type === 'shortcut'}
							<Shortcut properties={node.properties} />
						{:else}
							<ComponentHost {node} />
						{/if}
					{/snippet}
					<div
						class="hp-item {visibilityClasses(node.visibility)}"
						style={grid ? styleString(spanVars(node.layout?.col_span, grid)) : undefined}
						style:justify-self={node.layout?.align === 'start'
							? 'start'
							: node.layout?.align === 'end'
								? 'end'
								: undefined}
					>
						{#if wrappers?.component}
							{@render wrappers.component({
								node,
								parentId: section.id,
								index: i,
								children: child
							})}
						{:else}
							{@render child()}
						{/if}
					</div>
				{/each}
				{#if items.length === 0 && wrappers?.emptySection}
					{@render wrappers.emptySection({ section })}
				{/if}
			{/snippet}
			{#if wrappers?.list}
				{@render wrappers.list({
					parentId: section.id,
					kind: section.type,
					items,
					children: listItems,
					className: `hp-list layout-${layoutKind}`,
					style: ''
				})}
			{:else}
				<div class="hp-list layout-{layoutKind}">{@render listItems()}</div>
			{/if}
		{/if}
	</section>
{/snippet}

{#snippet widgetChild()}
	{#if section.type === 'widget'}<ComponentHost node={section.component} />{/if}
{/snippet}

{#if wrappers?.section}
	{@render wrappers.section({ section, index, children: body })}
{:else}
	{@render body()}
{/if}

<style>
	.hp-section {
		min-width: 0;
	}
	.styled {
		padding: var(--section-pad, 0);
		border-radius: var(--section-radius, 0);
		background: var(--section-bg, transparent);
	}
	.bordered {
		border: 1px solid var(--hp-border);
	}
	.hp-section-title {
		margin: 0 0 0.75rem;
		font-size: 0.78rem;
		font-weight: 600;
		letter-spacing: 0.07em;
		text-transform: uppercase;
		color: var(--hp-muted);
	}
	:global(.hp-list.layout-grid) {
		display: grid;
		grid-template-columns: repeat(var(--cols, 4), minmax(0, 1fr));
		gap: var(--gap, 16px);
	}
	:global(.hp-list.layout-horizontal) {
		display: flex;
		flex-wrap: wrap;
		gap: var(--gap, 16px);
	}
	:global(.hp-list.layout-horizontal > *) {
		flex: 1 1 8.5rem;
		max-width: 14rem;
	}
	:global(.hp-list.layout-vertical) {
		display: flex;
		flex-direction: column;
		gap: var(--gap, 12px);
	}
	:global(.hp-list.layout-grid > .hp-item),
	:global(.hp-list.layout-grid > * > .hp-item) {
		grid-column: span var(--span, 1);
		min-width: 0;
	}
	@container hp (max-width: 1023px) {
		:global(.hp-list.layout-grid) {
			grid-template-columns: repeat(var(--cols-t, 3), minmax(0, 1fr));
			gap: var(--gap-t, 16px);
		}
		:global(.hp-list.layout-grid > .hp-item) {
			grid-column: span var(--span-t, 1);
		}
	}
	@container hp (max-width: 599px) {
		:global(.hp-list.layout-grid) {
			grid-template-columns: repeat(var(--cols-m, 2), minmax(0, 1fr));
			gap: var(--gap-m, 12px);
		}
		:global(.hp-list.layout-grid > .hp-item) {
			grid-column: span var(--span-m, 1);
		}
	}
</style>
