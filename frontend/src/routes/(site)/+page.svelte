<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.ts';
	import LayoutTemplate from '@lucide/svelte/icons/layout-template';
	import MousePointerClick from '@lucide/svelte/icons/mouse-pointer-click';
	import Palette from '@lucide/svelte/icons/palette';
	import Globe from '@lucide/svelte/icons/globe';
	import Code from '@lucide/svelte/icons/code';
	import { page } from '$app/state';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const features = [
		{
			icon: MousePointerClick,
			title: 'Drag-and-drop editor',
			text: 'Arrange shortcuts, groups and widgets visually. Undo, redo and autosave included.'
		},
		{
			icon: Palette,
			title: 'Themes that feel like yours',
			text: 'Colors, gradients, background images and fonts with live preview on every screen size.'
		},
		{
			icon: Globe,
			title: 'Publish to your own URL',
			text: 'One click gives you a fast public page you can set as your browser homepage.'
		},
		{
			icon: Code,
			title: 'HTML & CSS when you want it',
			text: 'Advanced blocks run in an isolated sandbox, so your page stays safe and fast.'
		}
	];
</script>

<svelte:head>
	<title>Homepaginator — your personal browser start page</title>
	<meta
		name="description"
		content="Design a personal browser homepage with a drag-and-drop editor, then publish it to your own URL."
	/>
</svelte:head>

<header class="mx-auto flex h-16 max-w-6xl items-center justify-between px-5">
	<a href="/" class="flex items-center gap-2 font-semibold">
		<span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground">
			<LayoutTemplate class="size-4" />
		</span>
		Homepaginator
	</a>
	<nav class="flex items-center gap-2">
		{#if data.signedIn}
			<Button href="/dashboard">Open dashboard</Button>
		{:else}
			<Button href="/login" variant="ghost">Sign in</Button>
			<Button href="/register">Get started</Button>
		{/if}
	</nav>
</header>

<main>
	{#if page.url.searchParams.has('deleted')}
		<p
			class="mx-auto mt-4 max-w-md rounded-lg bg-muted px-4 py-2 text-center text-sm"
			role="status"
		>
			Your account has been deleted.
		</p>
	{/if}
	<section class="mx-auto max-w-6xl px-5 pt-16 pb-12 text-center sm:pt-24">
		<h1 class="mx-auto max-w-3xl text-4xl font-semibold tracking-tight text-balance sm:text-6xl">
			Your browser’s start page, designed by you.
		</h1>
		<p class="mx-auto mt-5 max-w-xl text-lg text-pretty text-muted-foreground">
			Build a beautiful homepage with shortcuts, widgets and themes — no code required — and publish
			it to a link you can open anywhere.
		</p>
		<div class="mt-8 flex flex-wrap justify-center gap-3">
			<Button href={data.signedIn ? '/dashboard' : '/register'} size="lg">
				{data.signedIn ? 'Go to dashboard' : 'Create your homepage'}
			</Button>
			<Button href={data.signedIn ? '/templates' : '/login'} size="lg" variant="outline">
				{data.signedIn ? 'Browse templates' : 'Sign in'}
			</Button>
		</div>
	</section>

	<section class="mx-auto max-w-5xl px-5" aria-hidden="true">
		<div
			class="overflow-hidden rounded-2xl border bg-[linear-gradient(160deg,#0f1117,#1b2140_55%,#26305c)] p-8 shadow-xl sm:p-14"
		>
			<div class="mx-auto max-w-2xl space-y-6">
				<p
					class="text-center text-6xl font-semibold tracking-tight text-white/90 tabular-nums sm:text-7xl"
				>
					09:41
				</p>
				<div
					class="mx-auto flex h-12 max-w-xl items-center rounded-2xl border border-white/10 bg-white/5 px-4 text-sm text-white/40"
				>
					Search the web
				</div>
				<div class="grid grid-cols-4 gap-3 sm:grid-cols-6">
					{#each ['Mail', 'Calendar', 'Docs', 'News', 'Music', 'Code'] as label (label)}
						<div
							class="flex aspect-square flex-col items-center justify-center gap-2 rounded-xl border border-white/10 bg-white/[0.06] text-xs text-white/70"
						>
							<span class="size-7 rounded-lg bg-[#7c9cff]/25"></span>{label}
						</div>
					{/each}
				</div>
			</div>
		</div>
	</section>

	<section
		class="mx-auto grid max-w-6xl gap-6 px-5 py-20 sm:grid-cols-2 lg:grid-cols-4"
		aria-label="Features"
	>
		{#each features as f (f.title)}
			{const Icon = $derived(f.icon)}
			<div class="rounded-xl border p-5">
				<span class="grid size-10 place-items-center rounded-lg bg-primary/10 text-primary">
					<Icon class="size-5" aria-hidden="true" />
				</span>
				<h2 class="mt-4 font-semibold">{f.title}</h2>
				<p class="mt-1 text-sm text-muted-foreground">{f.text}</p>
			</div>
		{/each}
	</section>
</main>

<footer class="border-t py-8 text-center text-sm text-muted-foreground">Homepaginator</footer>
