<script lang="ts">
	import type { ShortcutProps } from '#lib/schemas/config.ts';
	import { safeHref } from '../context.ts';
	import { safeColor } from '#lib/themes/theme.ts';
	import ShortcutIcon from './ShortcutIcon.svelte';

	interface Props {
		properties: ShortcutProps;
		variant?: 'tile' | 'row';
	}
	let { properties: p, variant = 'tile' }: Props = $props();
	const href = $derived(safeHref(p.url));
	const host = $derived.by(() => {
		try {
			return new URL(p.url).hostname.replace(/^www\./, '');
		} catch {
			return '';
		}
	});
</script>

<a
	class={['hp-shortcut', { row: variant === 'row' }]}
	{href}
	target={p.open_in_new_tab ? '_blank' : undefined}
	rel={p.open_in_new_tab ? 'noopener noreferrer' : undefined}
	title={p.description ?? host}
	style:--tile-bg={p.background ? safeColor(p.background, '') : undefined}
>
	<span class="icon"><ShortcutIcon icon={p.icon} color={p.icon_color} /></span>
	<span class="label">
		<span class="title">{p.title}</span>
		{#if variant === 'row' && p.description}<span class="desc">{p.description}</span>{/if}
	</span>
</a>

<style>
	.hp-shortcut {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.55rem;
		min-height: 6.25rem;
		padding: 0.9rem 0.6rem;
		border-radius: var(--hp-radius);
		background: var(--tile-bg, var(--hp-surface));
		border: 1px solid var(--hp-border);
		color: var(--hp-text);
		text-decoration: none;
		transition:
			background-color 150ms ease,
			transform 150ms ease,
			border-color 150ms ease;
		min-width: 0;
	}
	.hp-shortcut:hover {
		background: var(--tile-bg, var(--hp-surface-hover));
		border-color: color-mix(in srgb, var(--hp-accent) 45%, transparent);
		transform: translateY(-1px);
	}
	.hp-shortcut:focus-visible {
		outline: 2px solid var(--hp-accent);
		outline-offset: 2px;
	}
	.icon {
		display: grid;
		place-items: center;
		width: 2.5rem;
		height: 2.5rem;
		border-radius: calc(var(--hp-radius) * 0.7);
		background: color-mix(in srgb, var(--hp-accent) 14%, transparent);
		color: var(--hp-accent);
	}
	.label {
		display: flex;
		flex-direction: column;
		min-width: 0;
		max-width: 100%;
		text-align: center;
	}
	.title {
		font-size: 0.875rem;
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.desc {
		font-size: 0.78rem;
		color: var(--hp-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.row {
		flex-direction: row;
		justify-content: flex-start;
		min-height: 3.25rem;
		padding: 0.55rem 0.8rem;
	}
	.row .icon {
		width: 2rem;
		height: 2rem;
	}
	.row .label {
		text-align: left;
	}
	@media (prefers-reduced-motion: reduce) {
		.hp-shortcut {
			transition: none;
		}
		.hp-shortcut:hover {
			transform: none;
		}
	}
</style>
