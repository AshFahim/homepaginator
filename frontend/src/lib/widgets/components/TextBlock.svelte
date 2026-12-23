<script lang="ts">
	import type { z } from 'zod';
	import type { textProps } from '#lib/schemas/config.ts';
	import { fontStack } from '#lib/themes/fonts.ts';
	import { safeColor } from '#lib/themes/theme.ts';

	interface Props {
		properties: z.infer<typeof textProps>;
	}
	let { properties: p }: Props = $props();
	// Page title is the (visually hidden) h1, so heading levels 1–3 render as h2–h4.
	const tag = (level: number | undefined) => `h${Math.min(4, Math.max(2, (level ?? 2) + 1))}`;
</script>

<div
	class="hp-text"
	style:text-align={p.align ?? 'start'}
	style:font-size={p.typography?.size
		? `${Math.min(128, Math.max(10, p.typography.size))}px`
		: undefined}
	style:font-weight={p.typography?.weight}
	style:font-family={fontStack(p.typography?.font_family)}
	style:color={p.typography?.color ? safeColor(p.typography.color, '') : undefined}
>
	{#each p.blocks as block, i (i)}
		{#if block.kind === 'heading'}
			<svelte:element this={tag(block.level)} class="heading level-{block.level ?? 2}">
				{block.text}
			</svelte:element>
		{:else}
			<p>{block.text}</p>
		{/if}
	{/each}
</div>

<style>
	.hp-text {
		color: var(--hp-text);
		line-height: 1.55;
		white-space: pre-line;
		overflow-wrap: anywhere;
	}
	.hp-text :global(.heading) {
		margin: 0 0 0.35em;
		line-height: 1.2;
		letter-spacing: -0.01em;
		font-weight: 600;
	}
	.hp-text :global(.level-1) {
		font-size: 2em;
	}
	.hp-text :global(.level-2) {
		font-size: 1.45em;
	}
	.hp-text :global(.level-3) {
		font-size: 1.15em;
	}
	p {
		margin: 0 0 0.6em;
		color: var(--hp-muted);
	}
	p:last-child {
		margin-bottom: 0;
	}
</style>
