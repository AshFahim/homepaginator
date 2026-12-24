<script lang="ts">
	import PageHeader from '#lib/components/dashboard/PageHeader.svelte';
	import HomepageCard from '#lib/components/dashboard/HomepageCard.svelte';
	import EmptyState from '#lib/components/dashboard/EmptyState.svelte';
	import CreateHomepageDialog from '#lib/components/dashboard/CreateHomepageDialog.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import LayoutTemplate from '@lucide/svelte/icons/layout-template';
	import Files from '@lucide/svelte/icons/files';
	import Globe from '@lucide/svelte/icons/globe';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const welcome = $derived(page.url.searchParams.has('welcome'));
	const firstName = $derived(data.user.display_name.split(' ')[0]);
	const refresh = () => invalidate('app:homepages');
</script>

<svelte:head><title>Overview · Homepaginator</title></svelte:head>

<PageHeader
	title={welcome ? `Welcome, ${firstName}!` : `Hi, ${firstName}`}
	description="Design, publish and share your browser start pages."
>
	{#snippet actions()}<CreateHomepageDialog />{/snippet}
</PageHeader>

<div class="space-y-8 px-5 py-6 sm:px-8">
	<section class="grid gap-4 sm:grid-cols-3" aria-label="Summary">
		<div class="rounded-xl border bg-card p-4">
			<p class="flex items-center gap-2 text-sm text-muted-foreground">
				<Files class="size-4" /> Homepages
			</p>
			<p class="mt-1 text-3xl font-semibold tabular-nums">{data.counts.total}</p>
		</div>
		<div class="rounded-xl border bg-card p-4">
			<p class="flex items-center gap-2 text-sm text-muted-foreground">
				<Globe class="size-4" /> Published
			</p>
			<p class="mt-1 text-3xl font-semibold tabular-nums">{data.counts.published}</p>
		</div>
		<div class="flex flex-col justify-between rounded-xl border bg-card p-4">
			<p class="text-sm text-muted-foreground">Your public address</p>
			<a
				href="/u/{data.user.username}"
				target="_blank"
				rel="noopener"
				class="mt-1 inline-flex items-center gap-1 truncate text-sm font-medium text-primary hover:underline"
			>
				/u/{data.user.username}
				<ExternalLink class="size-3.5" />
			</a>
		</div>
	</section>

	<section aria-labelledby="recent-heading">
		<div class="mb-4 flex items-center justify-between">
			<h2 id="recent-heading" class="font-semibold">Recent homepages</h2>
			{#if data.counts.total > data.recent.length}<Button
					href="/homepages"
					variant="ghost"
					size="sm"
				>
					View all
				</Button>{/if}
		</div>
		{#if data.recent.length}
			<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
				{#each data.recent as homepage (homepage.id)}
					<HomepageCard {homepage} username={data.user.username} onchange={refresh} />
				{/each}
			</div>
		{:else}
			<EmptyState
				icon={LayoutTemplate}
				title="Create your first homepage"
				description="Start from a clean layout or pick a template, then set it as your browser's start page."
			>
				{#snippet action()}
					<div class="flex flex-wrap justify-center gap-2">
						<CreateHomepageDialog label="Create homepage" />
						<Button href="/templates" variant="outline">Browse templates</Button>
					</div>
				{/snippet}
			</EmptyState>
		{/if}
	</section>

	<section class="rounded-xl border bg-card p-5" aria-labelledby="howto-heading">
		<h2 id="howto-heading" class="font-semibold">Use it as your browser homepage</h2>
		<ol class="mt-2 list-decimal space-y-1 pl-5 text-sm text-muted-foreground">
			<li>
				Publish a homepage and set it as your default (it appears at <code class="text-foreground">
					/u/{data.user.username}
				</code>).
			</li>
			<li>Make it <strong>Public</strong> or <strong>Unlisted</strong> in its settings.</li>
			<li>In your browser settings, set “On startup / Home page” to that address.</li>
		</ol>
	</section>
</div>
