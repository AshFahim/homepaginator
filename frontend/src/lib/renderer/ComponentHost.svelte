<script lang="ts">
	import type { Component } from '#lib/schemas/config.ts';
	import { REGISTRY } from '#lib/widgets/registry.ts';

	interface Props {
		node: Component;
	}
	let { node }: Props = $props();
	const def = $derived(REGISTRY[node.type]);
	const Widget = $derived(def?.component);
</script>

{#if Widget}
	<svelte:boundary
		onerror={(e) => {
			if (import.meta.env.DEV) console.warn(`[homepage] ${node.type} ${node.id} failed`, e);
		}}
	>
		<Widget properties={node.properties} id={node.id} />
		{#snippet failed()}
			{#if !def.decorative}
				<div class="hp-unavailable" role="note">This block is unavailable right now.</div>
			{/if}
		{/snippet}
	</svelte:boundary>
{/if}

<style>
	.hp-unavailable {
		padding: 1rem;
		border-radius: var(--hp-radius);
		border: 1px dashed var(--hp-border);
		color: var(--hp-muted);
		font-size: 0.85rem;
		text-align: center;
	}
</style>
