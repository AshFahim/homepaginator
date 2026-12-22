<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Label } from '#lib/components/ui/label/index.ts';

	interface Props {
		id: string;
		label: string;
		errors?: string[] | undefined;
		hint?: string;
		children: Snippet<[{ id: string; invalid: boolean; describedBy: string | undefined }]>;
	}
	let { id, label, errors, hint, children }: Props = $props();
	const invalid = $derived(!!errors?.length);
	const describedBy = $derived(
		[hint && `${id}-hint`, invalid && `${id}-error`].filter(Boolean).join(' ') || undefined
	);
</script>

<div class="grid gap-1.5">
	<Label for={id}>{label}</Label>
	{@render children({ id, invalid, describedBy })}
	{#if hint && !invalid}<p id="{id}-hint" class="text-xs text-muted-foreground">{hint}</p>{/if}
	{#if invalid}<p id="{id}-error" class="text-xs text-destructive" role="alert">
			{errors?.[0]}
		</p>{/if}
</div>
