<script lang="ts">
	import type { z } from 'zod';
	import type { searchProps } from '#lib/schemas/config.ts';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { useRenderContext } from '../context.ts';

	/** Hard-coded provider endpoints; the configuration stores only the provider id. */
	const PROVIDERS = {
		google: { action: 'https://www.google.com/search', label: 'Google' },
		bing: { action: 'https://www.bing.com/search', label: 'Bing' },
		duckduckgo: { action: 'https://duckduckgo.com/', label: 'DuckDuckGo' },
		brave: { action: 'https://search.brave.com/search', label: 'Brave Search' }
	} as const;

	interface Props {
		properties: z.infer<typeof searchProps>;
		id: string;
	}
	let { properties: p, id }: Props = $props();
	const getCtx = useRenderContext();
	const ctx = $derived(getCtx());
	const provider = $derived(PROVIDERS[p.provider] ?? PROVIDERS.duckduckgo);
</script>

<form class="hp-search" method="GET" action={provider.action} role="search">
	<label for="q-{id}" class="sr-only">Search with {provider.label}</label>
	<SearchIcon size={18} aria-hidden="true" class="hp-search-icon" />
	<!-- svelte-ignore a11y_autofocus -->
	<input
		id="q-{id}"
		name="q"
		type="search"
		autocomplete="off"
		placeholder={p.placeholder ?? `Search with ${provider.label}`}
		autofocus={p.autofocus && ctx.mode === 'public'}
		maxlength="512"
	/>
	<button type="submit">Search</button>
</form>

<style>
	.hp-search {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		max-width: 44rem;
		margin-inline: auto;
		padding: 0.35rem 0.35rem 0.35rem 1rem;
		border-radius: calc(var(--hp-radius) + 6px);
		background: var(--hp-surface);
		border: 1px solid var(--hp-border);
		color: var(--hp-text);
		transition:
			border-color 150ms ease,
			box-shadow 150ms ease;
	}
	.hp-search:focus-within {
		border-color: color-mix(in srgb, var(--hp-accent) 70%, transparent);
		box-shadow: 0 0 0 4px color-mix(in srgb, var(--hp-accent) 18%, transparent);
	}
	.hp-search :global(.hp-search-icon) {
		flex: none;
		color: var(--hp-muted);
	}
	input {
		flex: 1;
		min-width: 0;
		height: 2.5rem;
		background: transparent;
		border: 0;
		outline: none;
		color: inherit;
		font: inherit;
		font-size: 1rem;
	}
	input::placeholder {
		color: var(--hp-muted);
	}
	button {
		flex: none;
		height: 2.4rem;
		padding: 0 1rem;
		border-radius: calc(var(--hp-radius) + 2px);
		border: 0;
		background: var(--hp-accent);
		color: #0b0c10;
		font: inherit;
		font-size: 0.875rem;
		font-weight: 600;
		cursor: pointer;
	}
	button:focus-visible {
		outline: 2px solid var(--hp-text);
		outline-offset: 2px;
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
</style>
