<script lang="ts">
	import type { Autosave } from '../autosave.svelte.ts';
	import Check from '@lucide/svelte/icons/check';
	import Loader from '@lucide/svelte/icons/loader-2';
	import CloudOff from '@lucide/svelte/icons/cloud-off';
	import CircleAlert from '@lucide/svelte/icons/circle-alert';
	import Dot from '@lucide/svelte/icons/dot';

	let { autosave }: { autosave: Autosave } = $props();
	const label = $derived(
		{
			saved: 'Saved',
			dirty: 'Unsaved changes',
			saving: 'Saving…',
			retrying: 'Offline — retrying',
			error: 'Save failed',
			conflict: 'Changed elsewhere',
			invalid: 'Can’t save — fix errors',
			unauthenticated: 'Signed out'
		}[autosave.status]
	);
	const tone = $derived(
		autosave.status === 'saved'
			? 'text-muted-foreground'
			: ['error', 'invalid', 'conflict', 'unauthenticated'].includes(autosave.status)
				? 'text-destructive'
				: autosave.status === 'retrying'
					? 'text-warning'
					: 'text-muted-foreground'
	);
</script>

<span
	class={['inline-flex items-center gap-1 text-xs whitespace-nowrap', tone]}
	role="status"
	aria-live="polite"
	title={autosave.errorMessage ?? undefined}
>
	{#if autosave.status === 'saved'}<Check
			class="size-3.5"
		/>{:else if autosave.status === 'saving'}<Loader
			class="size-3.5 animate-spin"
		/>{:else if autosave.status === 'retrying'}<CloudOff
			class="size-3.5"
		/>{:else if autosave.status === 'dirty'}<Dot class="size-3.5" />{:else}<CircleAlert
			class="size-3.5"
		/>{/if}
	{label}
	{#if ['invalid', 'error', 'unauthenticated'].includes(autosave.status)}
		<button type="button" class="underline" onclick={() => autosave.retry()}>Retry</button>
	{/if}
</span>
