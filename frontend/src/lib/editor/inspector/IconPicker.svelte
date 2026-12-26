<script lang="ts">
	import * as Popover from '#lib/components/ui/popover/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { ICON_COMPONENTS } from '#lib/widgets/icons.ts';
	import { ICONS, type ShortcutProps } from '#lib/schemas/config.ts';
	import { apiClient } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import { PUBLIC_ASSET_ORIGIN } from '$app/env/public';
	import AssetPicker from './AssetPicker.svelte';
	import Globe from '@lucide/svelte/icons/globe';

	interface Props {
		value: ShortcutProps['icon'];
		url: string;
		onchange: (v: ShortcutProps['icon']) => void;
	}
	let { value, url, onchange }: Props = $props();
	let open = $state(false);
	let q = $state('');
	let fetching = $state(false);
	let error = $state('');
	let assetOpen = $state(false);
	const list = $derived(ICONS.filter((i) => i.includes(q.toLowerCase())));
	const Current = $derived(
		value?.kind === 'lucide' ? (ICON_COMPONENTS[value.name] ?? Globe) : Globe
	);

	async function favicon() {
		fetching = true;
		error = '';
		try {
			const asset = await apiClient.fetchFavicon(url);
			onchange({ kind: 'favicon', asset_id: asset.id });
			open = false;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Could not fetch the icon.';
		} finally {
			fetching = false;
		}
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger
		class="flex h-9 w-full items-center gap-2 rounded-md border px-2 text-sm hover:bg-muted"
	>
		{#if value && value.kind !== 'lucide'}
			<img src="{PUBLIC_ASSET_ORIGIN}/assets/{value.asset_id}" alt="" class="size-5 rounded" />
			<span>{value.kind === 'favicon' ? 'Site icon' : 'Uploaded image'}</span>
		{:else}
			<Current class="size-4" aria-hidden="true" />
			<span>{value?.kind === 'lucide' ? value.name : 'Default'}</span>
		{/if}
		<span class="sr-only">Change icon</span>
	</Popover.Trigger>
	<Popover.Content class="w-72 p-2" align="start">
		<div class="mb-2 flex gap-1.5">
			<Button size="sm" variant="outline" class="flex-1" onclick={favicon} disabled={fetching}>
				{fetching ? 'Fetching…' : 'Use site icon'}
			</Button>
			<Button
				size="sm"
				variant="outline"
				class="flex-1"
				onclick={() => ((assetOpen = true), (open = false))}
			>
				Upload
			</Button>
		</div>
		{#if error}<p class="mb-2 text-xs text-destructive" role="alert">{error}</p>{/if}
		<Input bind:value={q} placeholder="Search icons" class="mb-2 h-8" aria-label="Search icons" />
		<div class="grid max-h-56 grid-cols-7 gap-1 overflow-y-auto" role="listbox" aria-label="Icons">
			{#each list as name (name)}
				{const Icon = $derived(ICON_COMPONENTS[name])}
				<button
					type="button"
					role="option"
					aria-selected={value?.kind === 'lucide' && value.name === name}
					title={name}
					class={[
						'grid aspect-square place-items-center rounded-md hover:bg-muted',
						value?.kind === 'lucide' && value.name === name && 'bg-primary/15 text-primary'
					]}
					onclick={() => (onchange({ kind: 'lucide', name }), (open = false))}
				>
					<Icon class="size-4" aria-label={name} />
				</button>
			{/each}
		</div>
	</Popover.Content>
</Popover.Root>

<AssetPicker
	bind:open={assetOpen}
	title="Choose an icon image"
	onpick={(a) => onchange({ kind: 'asset', asset_id: a.id })}
/>
