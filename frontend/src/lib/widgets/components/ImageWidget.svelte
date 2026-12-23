<script lang="ts">
	import type { z } from 'zod';
	import type { imageProps } from '#lib/schemas/config.ts';
	import { assetUrl, useRenderContext } from '../context.ts';

	interface Props {
		properties: z.infer<typeof imageProps>;
	}
	let { properties: p }: Props = $props();
	const getCtx = useRenderContext();
	const ctx = $derived(getCtx());
	const srcset = $derived(
		`${assetUrl(ctx, p.asset_id, 640)} 640w, ${assetUrl(ctx, p.asset_id, 1280)} 1280w, ${assetUrl(ctx, p.asset_id)} 2560w`
	);
</script>

<figure
	class="hp-image"
	style:justify-content={p.align === 'start'
		? 'flex-start'
		: p.align === 'end'
			? 'flex-end'
			: 'center'}
>
	<img
		src={assetUrl(ctx, p.asset_id, 1280)}
		{srcset}
		sizes="(max-width: 700px) 100vw, 900px"
		alt={p.decorative ? '' : p.alt}
		loading="lazy"
		decoding="async"
		style:object-fit={p.fit}
		style:border-radius="{Math.min(32, Math.max(0, p.radius))}px"
		style:max-height={p.max_height ? `${Math.min(1200, Math.max(40, p.max_height))}px` : undefined}
	/>
</figure>

<style>
	.hp-image {
		display: flex;
		margin: 0;
	}
	img {
		display: block;
		max-width: 100%;
		height: auto;
		background: var(--hp-surface);
	}
</style>
