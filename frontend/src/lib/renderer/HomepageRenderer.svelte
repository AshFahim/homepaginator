<script lang="ts">
	import type { HomepageConfig } from '#lib/schemas/config.ts';
	import { setRenderContext, type RenderContext } from '#lib/widgets/context.ts';
	import { styleString, themeVars, safeColor } from '#lib/themes/theme.ts';
	import SectionView from './SectionView.svelte';
	import type { NodeWrappers } from './types.ts';
	import './fonts.css';

	interface Props {
		config: HomepageConfig;
		context: RenderContext;
		wrappers?: NodeWrappers;
		/** `fill` covers the viewport (public page); `contained` fits the editor canvas. */
		fill?: boolean;
	}
	let { config, context, wrappers, fill = true }: Props = $props();
	setRenderContext(() => context);

	const vars = $derived(styleString(themeVars(config.theme)));
	const bg = $derived(config.theme.background);
	const maxWidth = $derived(Math.min(3840, Math.max(320, config.layout.max_width)));
	const gap = $derived(Math.min(96, Math.max(0, config.layout.gap)));
	const bgUrl = (id: string, w?: number) =>
		w ? `${context.assetOrigin}/assets/${id}/w/${w}` : `${context.assetOrigin}/assets/${id}`;
</script>

<div class={['hp-root', { fill }]} style={vars}>
	{#if bg.type === 'image'}
		<img
			class="hp-bg-image"
			src={bgUrl(bg.asset_id, 1280)}
			srcset="{bgUrl(bg.asset_id, 640)} 640w, {bgUrl(bg.asset_id, 1280)} 1280w, {bgUrl(
				bg.asset_id
			)} 2560w"
			sizes="100vw"
			alt=""
			fetchpriority="high"
			decoding="async"
			style:object-position={bg.position}
			style:object-fit={bg.size}
			style:filter={bg.blur ? `blur(${Math.min(20, Math.max(0, bg.blur))}px)` : undefined}
		/>
		{#if bg.overlay}
			<div
				class="hp-bg-overlay"
				style:background={safeColor(bg.overlay.color, '#000000')}
				style:opacity={Math.min(1, Math.max(0, bg.overlay.opacity))}
			></div>
		{/if}
	{/if}
	<main
		class={['hp-main', { grid: config.layout.type === 'grid' }]}
		style:max-width="{maxWidth}px"
		style:gap="{gap}px"
	>
		<h1 class="hp-sr-only">{config.metadata.name}</h1>
		{#snippet sections()}
			{#each config.sections as section, i (section.id)}
				<div class={['hp-section-slot', { full: section.type === 'widget' }]}>
					<SectionView {section} index={i} {wrappers} />
				</div>
			{/each}
		{/snippet}
		{#if wrappers?.list}
			{@render wrappers.list({
				parentId: 'page',
				kind: 'page',
				items: config.sections,
				children: sections,
				className: 'hp-page-list',
				style: `gap: ${gap}px`
			})}
		{:else}
			{@render sections()}
		{/if}
	</main>
</div>

<style>
	.hp-root {
		position: relative;
		isolation: isolate;
		container: hp / inline-size;
		background: var(--hp-bg);
		color: var(--hp-text);
		font-family: var(--hp-font);
		line-height: 1.5;
		-webkit-font-smoothing: antialiased;
	}
	.hp-root.fill {
		min-height: 100vh;
		min-height: 100dvh;
	}
	.hp-root :global(*),
	.hp-root :global(*::before),
	.hp-root :global(*::after) {
		box-sizing: border-box;
	}
	.hp-bg-image,
	.hp-bg-overlay {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		z-index: -1;
	}
	.hp-bg-image {
		transform: scale(1.02);
	}
	.hp-main {
		display: flex;
		flex-direction: column;
		margin-inline: auto;
		padding: clamp(1.5rem, 6vh, 5rem) clamp(1rem, 4vw, 2.5rem) 4rem;
	}
	.hp-main :global(.hp-page-list) {
		display: flex;
		flex-direction: column;
	}
	.hp-main.grid :global(.hp-page-list),
	.hp-main.grid:not(:has(.hp-page-list)) {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		align-items: start;
	}
	.hp-main.grid :global(.hp-section-slot.full) {
		grid-column: 1 / -1;
	}
	.hp-sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
	@container hp (min-width: 1024px) {
		.hp-root :global(.hp-hide-d) {
			display: none !important;
		}
	}
	@container hp (min-width: 600px) and (max-width: 1023px) {
		.hp-root :global(.hp-hide-t) {
			display: none !important;
		}
	}
	@container hp (max-width: 599px) {
		.hp-root :global(.hp-hide-m) {
			display: none !important;
		}
	}
</style>
