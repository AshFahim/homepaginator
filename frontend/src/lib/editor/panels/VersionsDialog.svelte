<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import HomepageRenderer from '#lib/renderer/HomepageRenderer.svelte';
	import { apiClient } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import { homepageConfig, type HomepageConfig } from '#lib/schemas/config.ts';
	import type { Version } from '#lib/types/api.ts';
	import type { RenderContext } from '#lib/widgets/context.ts';
	import { relativeTime } from '#lib/components/dashboard/relative-time.ts';

	interface Props {
		open: boolean;
		homepageId: string;
		context: RenderContext;
		onrestore: (versionId: string) => Promise<void>;
	}
	let { open = $bindable(), homepageId, context, onrestore }: Props = $props();
	let versions = $state<Version[]>([]);
	let loading = $state(false);
	let error = $state('');
	let selected = $state<string | null>(null);
	let preview = $state<HomepageConfig | null>(null);
	let restoring = $state(false);

	$effect(() => {
		if (!open) return;
		loading = true;
		error = '';
		preview = null;
		selected = null;
		apiClient
			.versions(homepageId)
			.then((v) => (versions = v))
			.catch((e) => (error = e instanceof ApiError ? e.message : 'Could not load versions.'))
			.finally(() => (loading = false));
	});

	async function show(id: string) {
		selected = id;
		preview = null;
		try {
			const cfg = await apiClient.versionConfiguration(homepageId, id);
			const parsed = homepageConfig.safeParse(cfg);
			preview = parsed.success ? parsed.data : null;
		} catch {
			error = 'Could not load this version.';
		}
	}

	async function restore() {
		if (!selected) return;
		restoring = true;
		try {
			await onrestore(selected);
			open = false;
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'Restore failed.';
		} finally {
			restoring = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="flex h-[80vh] flex-col sm:max-w-5xl">
		<Dialog.Header>
			<Dialog.Title>Version history</Dialog.Title>
			<Dialog.Description>
				Every publish is saved. Restoring copies a version into your draft; it isn’t published until
				you publish again.
			</Dialog.Description>
		</Dialog.Header>
		{#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
		<div class="grid min-h-0 flex-1 gap-3 md:grid-cols-[14rem_1fr]">
			<ul class="space-y-1 overflow-y-auto" aria-label="Published versions" aria-busy={loading}>
				{#each versions as v (v.id)}
					<li>
						<button
							type="button"
							class={[
								'w-full rounded-md border px-3 py-2 text-left text-sm',
								selected === v.id ? 'border-primary bg-primary/5' : 'hover:bg-muted'
							]}
							onclick={() => show(v.id)}
							aria-pressed={selected === v.id}
						>
							<span class="font-medium">Version {v.version_number}</span>
							{#if v.is_current}<span
									class="ml-1 rounded-full bg-success/15 px-1.5 text-[10px] text-success"
								>
									Live
								</span>{/if}
							<span class="block text-xs text-muted-foreground">
								<time datetime={v.created_at}>{relativeTime(v.created_at)}</time>
							</span>
						</button>
					</li>
				{:else}
					<li class="p-2 text-sm text-muted-foreground">
						{loading ? 'Loading…' : 'Nothing published yet.'}
					</li>
				{/each}
			</ul>
			<div class="relative min-h-0 overflow-auto rounded-md border bg-muted">
				{#if preview}
					<div inert class="pointer-events-none">
						<HomepageRenderer config={preview} {context} fill={false} />
					</div>
				{:else}
					<p class="grid h-full place-items-center text-sm text-muted-foreground">
						{selected ? 'Loading preview…' : 'Select a version to preview it.'}
					</p>
				{/if}
			</div>
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)}>Close</Button>
			<Button disabled={!selected || restoring} onclick={restore}>
				{restoring ? 'Restoring…' : 'Restore to draft'}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
