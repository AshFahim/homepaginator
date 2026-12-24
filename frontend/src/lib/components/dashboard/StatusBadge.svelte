<script lang="ts">
	import type { HomepageStatus, Visibility } from '#lib/types/api.ts';
	import Globe from '@lucide/svelte/icons/globe';
	import Link from '@lucide/svelte/icons/link';
	import Lock from '@lucide/svelte/icons/lock';

	let {
		status,
		visibility,
		unpublishedChanges = false
	}: { status: HomepageStatus; visibility?: Visibility; unpublishedChanges?: boolean } = $props();
	const labels = { draft: 'Draft', published: 'Published', archived: 'Archived' } as const;
	const visLabel = { public: 'Public', unlisted: 'Unlisted', private: 'Private' } as const;
</script>

<span class="inline-flex flex-wrap items-center gap-1.5">
	<span
		class={[
			'inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium',
			status === 'published' && 'bg-success/15 text-success',
			status === 'draft' && 'bg-muted text-muted-foreground',
			status === 'archived' && 'bg-warning/15 text-warning'
		]}
	>
		<span class="size-1.5 rounded-full bg-current" aria-hidden="true"></span>{labels[status]}
	</span>
	{#if visibility}
		<span
			class="inline-flex items-center gap-1 text-xs text-muted-foreground"
			title="Visibility: {visLabel[visibility]}"
		>
			{#if visibility === 'public'}<Globe
					class="size-3"
					aria-hidden="true"
				/>{:else if visibility === 'unlisted'}<Link class="size-3" aria-hidden="true" />{:else}<Lock
					class="size-3"
					aria-hidden="true"
				/>{/if}
			{visLabel[visibility]}
		</span>
	{/if}
	{#if unpublishedChanges}<span class="text-xs text-warning">· Unpublished changes</span>{/if}
</span>
