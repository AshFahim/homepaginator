<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
	import { apiClient } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import type { Asset } from '#lib/types/api.ts';
	import Upload from '@lucide/svelte/icons/upload';
	import Trash from '@lucide/svelte/icons/trash-2';
	import Check from '@lucide/svelte/icons/check';

	interface Props {
		open: boolean;
		selected?: string | null;
		title?: string;
		onpick: (asset: Asset) => void;
		oncancel?: () => void;
	}
	let {
		open = $bindable(),
		selected = null,
		title = 'Choose an image',
		onpick,
		oncancel
	}: Props = $props();
	let assets = $state<Asset[]>([]);
	let loading = $state(false);
	let uploading = $state(false);
	let error = $state('');

	$effect(() => {
		if (!open) return;
		loading = true;
		error = '';
		apiClient
			.listAssets('upload')
			.then((a) => (assets = a))
			.catch(() => (error = 'Could not load your images.'))
			.finally(() => (loading = false));
	});

	async function upload(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (file.size > 10 * 1024 * 1024) {
			error = 'Images must be 10 MB or smaller.';
			return;
		}
		uploading = true;
		error = '';
		try {
			const asset = await apiClient.uploadAsset(file);
			assets = [asset, ...assets];
			onpick(asset);
			open = false;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Upload failed.';
		} finally {
			uploading = false;
		}
	}

	async function remove(asset: Asset) {
		try {
			await apiClient.deleteAsset(asset.id);
			assets = assets.filter((a) => a.id !== asset.id);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Could not delete the image.';
		}
	}
</script>

<Dialog.Root bind:open onOpenChange={(o) => !o && oncancel?.()}>
	<Dialog.Content class="sm:max-w-2xl">
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
			<Dialog.Description>
				PNG, JPEG, WebP or GIF up to 10 MB. Images are optimized automatically.
			</Dialog.Description>
		</Dialog.Header>
		{#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
		<label class={buttonVariants({ variant: 'outline' })}>
			<Upload />
			{uploading ? 'Uploading…' : 'Upload image'}
			<input
				type="file"
				accept="image/png,image/jpeg,image/webp,image/gif"
				class="sr-only"
				onchange={upload}
				disabled={uploading}
			/>
		</label>
		<div
			class="grid max-h-[50vh] grid-cols-3 gap-2 overflow-y-auto sm:grid-cols-4"
			aria-busy={loading}
		>
			{#each assets as asset (asset.id)}
				<div class="group relative">
					<button
						type="button"
						class={[
							'block aspect-square w-full overflow-hidden rounded-lg border-2 bg-muted',
							selected === asset.id
								? 'border-primary'
								: 'border-transparent hover:border-primary/40'
						]}
						onclick={() => (onpick(asset), (open = false))}
						aria-label="Use {asset.original_filename}"
					>
						<img src="{asset.url}/w/640" alt="" class="size-full object-cover" loading="lazy" />
						{#if selected === asset.id}<span
								class="absolute top-1 left-1 grid size-5 place-items-center rounded-full bg-primary text-primary-foreground"
							>
								<Check class="size-3" />
							</span>{/if}
					</button>
					<Button
						variant="secondary"
						size="icon-xs"
						class="absolute top-1 right-1 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
						aria-label="Delete {asset.original_filename}"
						onclick={() => remove(asset)}
					>
						<Trash />
					</Button>
				</div>
			{:else}
				<p class="col-span-full py-8 text-center text-sm text-muted-foreground">
					{loading ? 'Loading…' : 'No images yet. Upload one to get started.'}
				</p>
			{/each}
		</div>
	</Dialog.Content>
</Dialog.Root>
