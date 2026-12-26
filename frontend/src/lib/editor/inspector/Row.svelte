<script lang="ts">
	import type { Snippet } from 'svelte';
	let {
		label,
		id,
		error,
		hint,
		children
	}: { label: string; id: string; error?: string | null; hint?: string; children: Snippet } =
		$props();
</script>

<div class="grid gap-1">
	<label for={id} class="text-xs font-medium text-muted-foreground">{label}</label>
	{@render children()}
	{#if error}<p class="text-xs text-destructive" role="alert" id="{id}-err">
			{error}
		</p>{:else if hint}<p class="text-[11px] text-muted-foreground">{hint}</p>{/if}
</div>
