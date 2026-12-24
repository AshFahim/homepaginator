<script lang="ts">
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.ts';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
	import StatusBadge from './StatusBadge.svelte';
	import HomepageSettingsDialog from './HomepageSettingsDialog.svelte';
	import { relativeTime } from './relative-time.ts';
	import { apiClient, homepageApi } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import type { Homepage } from '#lib/types/api.ts';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import MoreHorizontal from '@lucide/svelte/icons/more-horizontal';
	import Pencil from '@lucide/svelte/icons/pencil';
	import Eye from '@lucide/svelte/icons/eye';
	import Copy from '@lucide/svelte/icons/copy';
	import Upload from '@lucide/svelte/icons/upload';
	import CloudOff from '@lucide/svelte/icons/cloud-off';
	import Archive from '@lucide/svelte/icons/archive';
	import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
	import Trash from '@lucide/svelte/icons/trash-2';
	import Star from '@lucide/svelte/icons/star';
	import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
	import ExternalLink from '@lucide/svelte/icons/external-link';

	interface Props {
		homepage: Homepage;
		username: string;
		onchange: () => void;
	}
	let { homepage, username, onchange }: Props = $props();
	let confirmDelete = $state(false);
	let settingsOpen = $state(false);
	let busy = $state(false);

	const publicUrl = $derived(
		homepage.slug ? `/p/${homepage.slug}` : homepage.is_default ? `/u/${username}` : null
	);

	async function run(label: string, fn: () => Promise<unknown>) {
		busy = true;
		try {
			await fn();
			toast.success(label);
			onchange();
		} catch (err) {
			toast.error(err instanceof ApiError ? err.message : 'Something went wrong.');
		} finally {
			busy = false;
		}
	}
</script>

<article
	class="group flex flex-col overflow-hidden rounded-xl border bg-card shadow-sm transition-shadow hover:shadow-md"
>
	<a
		href="/editor/{homepage.id}"
		class="relative block aspect-[16/9] overflow-hidden bg-[linear-gradient(150deg,#141824,#26305c)]"
		aria-label="Edit {homepage.name}"
	>
		<div
			class="absolute inset-0 grid place-items-center p-6 opacity-80 transition-opacity group-hover:opacity-100"
			aria-hidden="true"
		>
			<div class="w-3/4 space-y-2">
				<div class="mx-auto h-3 w-1/3 rounded bg-white/70"></div>
				<div class="mx-auto h-4 w-2/3 rounded-full bg-white/15"></div>
				<div class="grid grid-cols-4 gap-1.5 pt-1">
					{#each Array.from({ length: 4 }) as _, i (i)}<div
							class="aspect-square rounded-md bg-white/15"
						></div>{/each}
				</div>
			</div>
		</div>
		{#if homepage.is_default}
			<span
				class="absolute top-2 left-2 inline-flex items-center gap-1 rounded-full bg-black/50 px-2 py-0.5 text-[11px] text-white"
			>
				<Star class="size-3" /> Default
			</span>
		{/if}
	</a>
	<div class="flex flex-1 flex-col gap-2 p-4">
		<div class="flex items-start justify-between gap-2">
			<div class="min-w-0">
				<h3 class="truncate font-medium">{homepage.name}</h3>
				<p class="text-xs text-muted-foreground">
					Edited <time datetime={homepage.updated_at}>{relativeTime(homepage.updated_at)}</time>
				</p>
			</div>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger
					class={buttonVariants({ variant: 'ghost', size: 'icon-sm' })}
					aria-label="More actions for {homepage.name}"
					disabled={busy}
				>
					<MoreHorizontal />
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-52">
					<DropdownMenu.Item onSelect={() => goto(`/editor/${homepage.id}`)}>
						<Pencil /> Edit
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => goto(`/editor/${homepage.id}/preview`)}>
						<Eye /> Preview draft
					</DropdownMenu.Item>
					{#if publicUrl && homepage.status === 'published'}
						<DropdownMenu.Item onSelect={() => window.open(publicUrl, '_blank', 'noopener')}>
							<ExternalLink /> Open public page
						</DropdownMenu.Item>
					{/if}
					<DropdownMenu.Item onSelect={() => (settingsOpen = true)}>
						<SlidersHorizontal /> Settings & visibility
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					{#if homepage.status === 'published'}
						<DropdownMenu.Item
							onSelect={() => run('Homepage unpublished', () => apiClient.unpublish(homepage.id))}
						>
							<CloudOff /> Unpublish
						</DropdownMenu.Item>
					{:else if homepage.status === 'draft'}
						<DropdownMenu.Item
							onSelect={() => run('Homepage published', () => apiClient.publish(homepage.id))}
						>
							<Upload /> Publish
						</DropdownMenu.Item>
					{/if}
					{#if !homepage.is_default}
						<DropdownMenu.Item
							onSelect={() =>
								run(`Your /u/${username} page now shows “${homepage.name}”`, () =>
									apiClient.updateHomepage(homepage.id, { is_default: true })
								)}
						>
							<Star /> Set as default
						</DropdownMenu.Item>
					{/if}
					<DropdownMenu.Item
						onSelect={() => run('Homepage duplicated', () => apiClient.duplicate(homepage.id))}
					>
						<Copy /> Duplicate
					</DropdownMenu.Item>
					{#if homepage.status === 'archived'}
						<DropdownMenu.Item
							onSelect={() =>
								run('Homepage restored', () =>
									apiClient.updateHomepage(homepage.id, { archived: false })
								)}
						>
							<ArchiveRestore /> Restore
						</DropdownMenu.Item>
					{:else}
						<DropdownMenu.Item
							onSelect={() =>
								run('Homepage archived', () =>
									apiClient.updateHomepage(homepage.id, { archived: true })
								)}
						>
							<Archive /> Archive
						</DropdownMenu.Item>
					{/if}
					<DropdownMenu.Separator />
					<DropdownMenu.Item variant="destructive" onSelect={() => (confirmDelete = true)}>
						<Trash /> Delete
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
		<StatusBadge
			status={homepage.status}
			visibility={homepage.visibility}
			unpublishedChanges={homepage.has_unpublished_changes}
		/>
		<div class="mt-auto flex gap-2 pt-2">
			<Button href="/editor/{homepage.id}" size="sm" class="flex-1"><Pencil /> Edit</Button>
			<Button href="/editor/{homepage.id}/preview" size="sm" variant="outline">
				<Eye /> Preview
			</Button>
		</div>
	</div>
</article>

<HomepageSettingsDialog {homepage} bind:open={settingsOpen} onsaved={onchange} />

<AlertDialog.Root bind:open={confirmDelete}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>Delete “{homepage.name}”?</AlertDialog.Title>
			<AlertDialog.Description>
				The homepage, its published versions and its public address will be removed. This cannot be
				undone.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>Cancel</AlertDialog.Cancel>
			<AlertDialog.Action
				class={buttonVariants({ variant: 'destructive' })}
				disabled={busy}
				onclick={() =>
					run('Homepage deleted', () => homepageApi.remove(homepage.id)).then(
						() => (confirmDelete = false)
					)}
			>
				Delete homepage
			</AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
