<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { NAV } from './nav.ts';
	import UserMenu from './UserMenu.svelte';
	import LayoutTemplate from '@lucide/svelte/icons/layout-template';
	import type { User } from '#lib/types/api.ts';

	let { user, children }: { user: User; children: Snippet } = $props();
	const active = (href: string) =>
		page.url.pathname === href || page.url.pathname.startsWith(href + '/');
</script>

<a
	href="#main"
	class="sr-only z-50 rounded-md bg-primary px-3 py-2 text-primary-foreground focus:not-sr-only focus:fixed focus:top-3 focus:left-3"
>
	Skip to content
</a>

<div class="min-h-dvh md:grid md:grid-cols-[15rem_1fr]">
	<aside class="sticky top-0 hidden h-dvh flex-col border-r bg-sidebar md:flex">
		<a href="/dashboard" class="flex h-14 items-center gap-2 px-4 font-semibold tracking-tight">
			<span class="grid size-7 place-items-center rounded-lg bg-primary text-primary-foreground">
				<LayoutTemplate class="size-4" />
			</span>
			Homepaginator
		</a>
		<nav class="flex-1 space-y-0.5 px-2 py-3" aria-label="Main">
			{#each NAV as item (item.href)}
				{const Icon = $derived(item.icon)}
				<a
					href={item.href}
					aria-current={active(item.href) ? 'page' : undefined}
					class={[
						'flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm transition-colors',
						active(item.href)
							? 'bg-accent font-medium text-accent-foreground'
							: 'text-muted-foreground hover:bg-muted hover:text-foreground'
					]}
				>
					<Icon class="size-4" aria-hidden="true" />
					{item.label}
				</a>
			{/each}
		</nav>
		<div class="border-t p-2"><UserMenu {user} /></div>
	</aside>

	<header
		class="sticky top-0 z-30 flex h-14 items-center justify-between border-b bg-background/90 px-4 backdrop-blur md:hidden"
	>
		<a href="/dashboard" class="flex items-center gap-2 font-semibold">
			<span class="grid size-7 place-items-center rounded-lg bg-primary text-primary-foreground">
				<LayoutTemplate class="size-4" />
			</span>
			Homepaginator
		</a>
		<div class="w-10"><UserMenu {user} compact /></div>
	</header>

	<main id="main" class="min-w-0 pb-20 md:pb-0">{@render children()}</main>

	<nav
		class="fixed inset-x-0 bottom-0 z-30 grid grid-cols-4 border-t bg-background/95 backdrop-blur md:hidden"
		aria-label="Main"
	>
		{#each NAV as item (item.href)}
			{const Icon = $derived(item.icon)}
			<a
				href={item.href}
				aria-current={active(item.href) ? 'page' : undefined}
				class={[
					'flex flex-col items-center gap-0.5 py-2 text-[11px]',
					active(item.href) ? 'text-primary' : 'text-muted-foreground'
				]}
			>
				<Icon class="size-5" aria-hidden="true" />
				{item.label.replace('My ', '')}
			</a>
		{/each}
	</nav>
</div>
