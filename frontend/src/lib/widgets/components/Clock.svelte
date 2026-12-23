<script lang="ts">
	import type { z } from 'zod';
	import type { clockProps } from '#lib/schemas/config.ts';
	import { useRenderContext } from '../context.ts';
	import { formatClock } from '../time.ts';
	import { fontStack } from '#lib/themes/fonts.ts';
	import { safeColor } from '#lib/themes/theme.ts';

	interface Props {
		properties: z.infer<typeof clockProps>;
	}
	let { properties: p }: Props = $props();
	const getCtx = useRenderContext();
	// Start from the server's timestamp so SSR and hydration produce the same text.
	let now = $state(getCtx().now);

	$effect(() => {
		now = Date.now();
		const interval = setInterval(() => (now = Date.now()), p.show_seconds ? 1000 : 5000);
		return () => clearInterval(interval);
	});

	const text = $derived(
		formatClock(now, { format: p.format, seconds: p.show_seconds, timeZone: p.timezone })
	);
	const iso = $derived(new Date(now).toISOString());
</script>

<div
	class="hp-clock"
	data-hp-clock
	data-format={p.format}
	data-seconds={String(p.show_seconds)}
	data-tz={p.timezone}
	style:text-align={p.align ?? 'center'}
	style:font-size="{Math.min(128, Math.max(10, p.typography?.size ?? 56))}px"
	style:font-weight={p.typography?.weight ?? 600}
	style:font-family={fontStack(p.typography?.font_family)}
	style:color={p.typography?.color ? safeColor(p.typography.color, '') : undefined}
>
	<time datetime={iso}>{text}</time>
</div>

<style>
	.hp-clock {
		line-height: 1.05;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		color: var(--hp-text);
		min-height: 1.05em;
	}
</style>
