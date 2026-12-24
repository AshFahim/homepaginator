<script lang="ts">
	import PageHeader from '#lib/components/dashboard/PageHeader.svelte';
	import HomepageCard from '#lib/components/dashboard/HomepageCard.svelte';
	import EmptyState from '#lib/components/dashboard/EmptyState.svelte';
	import CreateHomepageDialog from '#lib/components/dashboard/CreateHomepageDialog.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import * as Tabs from '#lib/components/ui/tabs/index.ts';
	import { invalidate } from '$app/navigation';
	import Files from '@lucide/svelte/icons/files';
	import type { Homepage, HomepageList } from '#lib/types/api.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let extra = $state<Homepage[]>([]);
	let cursor = $state<string | null>(null);
	let loadingMore = $state(false);
	let loadError = $state('');
	let filter = $state<'all' | 'published' | 'draft' | 'archived'>('all');

	$effect(() => {
		// Reset pagination whenever the first page is reloaded.
		cursor = data.list.next_cursor;
		extra = [];
	});

	const items = $derived(
		[...data.list.items, ...extra].filter((h) => filter === 'all' || h.status === filter)
	);

	async function loadMore() {
		if (!cursor) return;
		loadingMore = true;
		loadError = '';
		try {
			const res = await fetch(`/api/homepages?limit=24&cursor=${encodeURIComponent(cursor)}`);
			if (!res.ok) throw new Error();
			const page = (await res.json()) as HomepageList;
			extra = [...extra, ...page.items];
			cursor = page.next_cursor;
		} catch {
			loadError = 'Could not load more homepages.';
		} finally {
			loadingMore = false;
		}
	}
	const refresh = () => invalidate('app:homepages');
</script>

<svelte:head><title>My homepages · Homepaginator</title></svelte:head>

<PageHeader
	title="My homepages"
	description="{data.list.counts.total} homepages · {data.list.counts.published} published"
>
	{#snippet actions()}<CreateHomepageDialog />{/snippet}
</PageHeader>

<div class="px-5 py-6 sm:px-8">
	{#if data.list.counts.total === 0}
		<EmptyState
			icon={Files}
			title="No homepages yet"
			description="Create a homepage to start designing your start page."
		>
			{#snippet action()}<CreateHomepageDialog label="Create homepage" />{/snippet}
		</EmptyState>
	{:else}
		<Tabs.Root bind:value={filter} class="mb-5">
			<Tabs.List aria-label="Filter by status">
				<Tabs.Trigger value="all">All</Tabs.Trigger>
				<Tabs.Trigger value="published">Published</Tabs.Trigger>
				<Tabs.Trigger value="draft">Drafts</Tabs.Trigger>
				<Tabs.Trigger value="archived">Archived</Tabs.Trigger>
			</Tabs.List>
		</Tabs.Root>
		{#if items.length}
			<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
				{#each items as homepage (homepage.id)}
					<HomepageCard {homepage} username={data.user.username} onchange={refresh} />
				{/each}
			</div>
		{:else}
			<p class="py-10 text-center text-sm text-muted-foreground">No homepages match this filter.</p>
		{/if}
		{#if cursor}
			<div class="mt-6 flex flex-col items-center gap-2">
				<Button variant="outline" onclick={loadMore} disabled={loadingMore}>
					{loadingMore ? 'Loading…' : 'Load more'}
				</Button>
				{#if loadError}<p class="text-sm text-destructive" role="alert">{loadError}</p>{/if}
			</div>
		{/if}
	{/if}
</div>
