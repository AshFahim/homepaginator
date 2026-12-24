<script lang="ts">
	import PageHeader from '#lib/components/dashboard/PageHeader.svelte';
	import MiniPreview from '#lib/components/dashboard/MiniPreview.svelte';
	import EmptyState from '#lib/components/dashboard/EmptyState.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { homepageApi } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import { goto } from '$app/navigation';
	import { toast } from 'svelte-sonner';
	import LayoutTemplate from '@lucide/svelte/icons/layout-template';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let category = $state('all');
	let busyId = $state<string | null>(null);
	const visible = $derived(
		data.templates.filter((t) => category === 'all' || t.category === category)
	);
	const label = (c: string) => c[0].toUpperCase() + c.slice(1);

	async function use(id: string) {
		busyId = id;
		try {
			const h = await homepageApi.fromTemplate(id);
			await goto(`/editor/${h.id}`);
		} catch (err) {
			toast.error(
				err instanceof ApiError ? err.message : 'Could not create a homepage from this template.'
			);
		} finally {
			busyId = null;
		}
	}
</script>

<svelte:head><title>Templates · Homepaginator</title></svelte:head>

<PageHeader title="Templates" description="Start from a ready-made design and make it yours." />

<div class="px-5 py-6 sm:px-8">
	<div class="mb-5 flex flex-wrap gap-2" role="group" aria-label="Filter by category">
		{#each ['all', ...data.categories] as c (c)}
			<Button
				size="sm"
				variant={category === c ? 'default' : 'outline'}
				aria-pressed={category === c}
				onclick={() => (category = c)}
			>
				{label(c)}
			</Button>
		{/each}
	</div>
	{#if visible.length}
		<div class="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
			{#each visible as t (t.id)}
				<article class="flex flex-col overflow-hidden rounded-xl border bg-card shadow-sm">
					<MiniPreview config={t.configuration} context={data.context} />
					<div class="flex flex-1 flex-col gap-1 border-t p-4">
						<div class="flex items-center justify-between gap-2">
							<h2 class="font-medium">{t.name}</h2>
							<span class="rounded-full bg-muted px-2 py-0.5 text-xs text-muted-foreground">
								{label(t.category)}
							</span>
						</div>
						<p class="text-sm text-muted-foreground">{t.description}</p>
						<Button class="mt-3" onclick={() => use(t.id)} disabled={busyId !== null}>
							{busyId === t.id ? 'Creating…' : 'Use template'}
						</Button>
					</div>
				</article>
			{/each}
		</div>
	{:else}
		<EmptyState
			icon={LayoutTemplate}
			title="No templates in this category"
			description="Try another category."
		/>
	{/if}
</div>
