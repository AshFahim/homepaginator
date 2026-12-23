<script lang="ts">
	import type { z } from 'zod';
	import type { dateProps } from '#lib/schemas/config.ts';
	import { useRenderContext } from '../context.ts';
	import { formatDate } from '../time.ts';
	import { fontStack } from '#lib/themes/fonts.ts';
	import { safeColor } from '#lib/themes/theme.ts';

	interface Props {
		properties: z.infer<typeof dateProps>;
	}
	let { properties: p }: Props = $props();
	const getCtx = useRenderContext();
	let now = $state(getCtx().now);
	$effect(() => {
		now = Date.now();
		const interval = setInterval(() => (now = Date.now()), 60_000);
		return () => clearInterval(interval);
	});
	const text = $derived(
		formatDate(now, { format: p.format, locale: p.locale, timeZone: p.timezone })
	);
</script>

<p
	class="hp-date"
	data-hp-date
	data-format={p.format}
	data-locale={p.locale}
	data-tz={p.timezone}
	style:text-align={p.align ?? 'center'}
	style:font-size={p.typography?.size
		? `${Math.min(128, Math.max(10, p.typography.size))}px`
		: undefined}
	style:font-weight={p.typography?.weight}
	style:font-family={fontStack(p.typography?.font_family)}
	style:color={p.typography?.color ? safeColor(p.typography.color, '') : undefined}
>
	<time datetime={new Date(now).toISOString().slice(0, 10)}>{text}</time>
</p>

<style>
	.hp-date {
		margin: 0;
		font-size: 1.05rem;
		color: var(--hp-muted);
	}
</style>
