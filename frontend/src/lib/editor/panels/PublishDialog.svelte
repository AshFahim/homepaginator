<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import type { Homepage, User } from '#lib/types/api.ts';
	import { PUBLIC_APP_ORIGIN } from '$app/env/public';
	import Copy from '@lucide/svelte/icons/copy';
	import Check from '@lucide/svelte/icons/check';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';

	interface Props {
		open: boolean;
		homepage: Homepage;
		user: User;
		onvisibility: (v: 'public' | 'unlisted') => void;
		onmakedefault: () => void;
	}
	let { open = $bindable(), homepage, user, onvisibility, onmakedefault }: Props = $props();
	let copied = $state(false);
	const path = $derived(
		homepage.is_default ? `/u/${user.username}` : homepage.slug ? `/p/${homepage.slug}` : null
	);
	const url = $derived(path ? `${PUBLIC_APP_ORIGIN}${path}` : null);

	async function copy() {
		if (!url) return;
		await navigator.clipboard.writeText(url);
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>🎉 Published</Dialog.Title>
			<Dialog.Description>
				Your changes are live. Visitors see this version until you publish again.
			</Dialog.Description>
		</Dialog.Header>
		{#if homepage.visibility === 'private'}
			<div class="flex gap-2 rounded-md bg-warning/15 p-3 text-sm">
				<TriangleAlert class="size-4 shrink-0 text-warning" />
				<div>
					<p>
						This homepage is <strong>private</strong>, so only you can see it in the editor. Choose
						who can open the public link:
					</p>
					<div class="mt-2 flex gap-2">
						<Button size="sm" onclick={() => onvisibility('unlisted')}>Anyone with the link</Button>
						<Button size="sm" variant="outline" onclick={() => onvisibility('public')}>
							Public
						</Button>
					</div>
				</div>
			</div>
		{/if}
		{#if url}
			<div class="flex items-center gap-2 rounded-md border p-2">
				<code class="min-w-0 flex-1 truncate text-sm">{url}</code>
				<Button size="icon-sm" variant="ghost" aria-label="Copy link" onclick={copy}>
					{#if copied}<Check />{:else}<Copy />{/if}
				</Button>
				<Button
					size="icon-sm"
					variant="ghost"
					aria-label="Open public page"
					href={path ?? undefined}
					target="_blank"
					rel="noopener"
				>
					<ExternalLink />
				</Button>
			</div>
			<span class="sr-only" aria-live="polite">{copied ? 'Link copied' : ''}</span>
		{:else}
			<p class="text-sm">
				This homepage has no public address yet.
				<button type="button" class="text-primary underline" onclick={onmakedefault}>
					Make it your default
				</button>
				to publish it at <code>/u/{user.username}</code>, or set a custom address in its settings.
			</p>
		{/if}
		<div class="rounded-md border p-3 text-xs text-muted-foreground">
			<p class="mb-1 font-medium text-foreground">Set it as your browser homepage</p>
			<p>
				Chrome/Edge: Settings → On startup → Open a specific page. Firefox: Settings → Home →
				Homepage and new windows → Custom URLs. Safari: Settings → General → Homepage.
			</p>
		</div>
		<Dialog.Footer><Button onclick={() => (open = false)}>Done</Button></Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
