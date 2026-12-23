<script lang="ts">
	import type { z } from 'zod';
	import type { bookmarkProps } from '#lib/schemas/config.ts';
	import Shortcut from './Shortcut.svelte';

	let { properties: p }: { properties: z.infer<typeof bookmarkProps> } = $props();
</script>

<section class="hp-bookmarks" aria-label={p.title ?? 'Bookmarks'}>
	{#if p.title}<h3 class="title">{p.title}</h3>{/if}
	{#if p.items.length}
		<ul class={{ grid: p.layout === 'grid' }}>
			{#each p.items as item (item.id)}
				<li><Shortcut properties={item.properties} variant="row" /></li>
			{/each}
		</ul>
	{:else}
		<p class="empty">No bookmarks yet.</p>
	{/if}
</section>

<style>
	.hp-bookmarks {
		padding: 0.9rem;
		border-radius: var(--hp-radius);
		background: var(--hp-surface);
		border: 1px solid var(--hp-border);
	}
	.title {
		margin: 0 0 0.6rem;
		font-size: 0.8rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--hp-muted);
	}
	ul {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ul.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
	}
	.empty {
		margin: 0;
		font-size: 0.85rem;
		color: var(--hp-muted);
	}
</style>
