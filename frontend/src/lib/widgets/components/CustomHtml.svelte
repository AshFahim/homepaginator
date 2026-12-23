<script lang="ts">
	import type { z } from 'zod';
	import type { customHtmlProps } from '#lib/schemas/config.ts';
	import { useRenderContext } from '../context.ts';

	interface Props {
		properties: z.infer<typeof customHtmlProps>;
		id: string;
	}
	let { properties: p, id }: Props = $props();
	const getCtx = useRenderContext();
	const ctx = $derived(getCtx());

	/**
	 * Custom HTML is rendered ONLY on the isolated sandbox origin, inside a sandboxed iframe
	 * without scripts or same-origin access. Never srcdoc, never {@html}.
	 */
	const src = $derived.by(() => {
		const component = encodeURIComponent(id);
		if (ctx.mode === 'editor' && ctx.previewToken) {
			return `${ctx.sandboxOrigin}/sandbox/preview/${encodeURIComponent(ctx.previewToken)}/${component}?r=${ctx.revision ?? 0}`;
		}
		if (ctx.versionId)
			return `${ctx.sandboxOrigin}/sandbox/v/${encodeURIComponent(ctx.versionId)}/${component}`;
		return null;
	});
	const height = $derived(Math.min(2000, Math.max(40, p.height)));
</script>

{#if src}
	<iframe
		{src}
		title={p.title}
		sandbox="allow-popups allow-popups-to-escape-sandbox"
		referrerpolicy="no-referrer"
		loading="lazy"
		class="hp-custom-html"
		style:height="{height}px"
	></iframe>
{:else}
	<div class="hp-custom-html placeholder" style:height="{height}px">
		<span>{p.title} (custom HTML preview loads after saving)</span>
	</div>
{/if}

<style>
	.hp-custom-html {
		display: block;
		width: 100%;
		border: 0;
		border-radius: var(--hp-radius);
		background: transparent;
	}
	.placeholder {
		display: grid;
		place-items: center;
		background: var(--hp-surface);
		border: 1px dashed var(--hp-border);
		color: var(--hp-muted);
		font-size: 0.85rem;
	}
</style>
