<script lang="ts">
	import type { ShortcutProps } from '#lib/schemas/config.ts';
	import { ICON_COMPONENTS } from '../icons.ts';
	import { assetUrl, useRenderContext } from '../context.ts';
	import { safeColor } from '#lib/themes/theme.ts';
	import GlobeIcon from '@lucide/svelte/icons/globe';

	interface Props {
		icon: ShortcutProps['icon'];
		color?: string;
		size?: number;
	}
	let { icon, color, size = 22 }: Props = $props();
	const getCtx = useRenderContext();
	const ctx = $derived(getCtx());
	const Lucide = $derived(
		icon?.kind === 'lucide' ? (ICON_COMPONENTS[icon.name] ?? GlobeIcon) : null
	);
</script>

{#if icon && icon.kind !== 'lucide'}
	<img
		src={assetUrl(ctx, icon.asset_id)}
		alt=""
		width={size}
		height={size}
		loading="lazy"
		decoding="async"
		class="hp-icon-img"
	/>
{:else}
	{const Icon = $derived(Lucide ?? GlobeIcon)}
	<Icon {size} color={safeColor(color, 'currentColor')} aria-hidden="true" strokeWidth={1.75} />
{/if}

<style>
	.hp-icon-img {
		width: var(--size, 22px);
		height: auto;
		border-radius: 6px;
		object-fit: contain;
	}
</style>
