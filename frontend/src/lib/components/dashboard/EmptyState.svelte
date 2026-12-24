<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	let {
		icon: Icon,
		title,
		description,
		action
	}: { icon: Component; title: string; description: string; action?: Snippet } = $props();
</script>

<div
	class="flex flex-col items-center justify-center rounded-xl border border-dashed px-6 py-16 text-center"
>
	<span class="mb-4 grid size-12 place-items-center rounded-xl bg-muted text-muted-foreground">
		<Icon class="size-6" aria-hidden="true" />
	</span>
	<h2 class="font-semibold">{title}</h2>
	<p class="mt-1 max-w-sm text-sm text-muted-foreground">{description}</p>
	{#if action}<div class="mt-5">{@render action()}</div>{/if}
</div>
