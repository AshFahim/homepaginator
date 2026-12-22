<script lang="ts">
	import type { LayoutProps } from './$types';
	import LayoutTemplate from '@lucide/svelte/icons/layout-template';
	let { children }: LayoutProps = $props();
</script>

<div class="grid min-h-dvh lg:grid-cols-[1fr_1.1fr]">
	<div class="flex flex-col px-6 py-8 sm:px-10">
		<a href="/" class="flex items-center gap-2 font-semibold">
			<span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground">
				<LayoutTemplate class="size-4" />
			</span>
			Homepaginator
		</a>
		<main class="flex flex-1 items-center justify-center py-10">
			<div class="w-full max-w-sm">{@render children()}</div>
		</main>
	</div>
	<aside
		class="relative hidden overflow-hidden bg-[linear-gradient(160deg,#0f1117,#1b2140_55%,#26305c)] lg:block"
		aria-hidden="true"
	>
		<div class="absolute inset-0 grid place-items-center p-12">
			<div class="w-full max-w-md space-y-4">
				<div class="text-center text-6xl font-semibold tracking-tight text-white/90 tabular-nums">
					09:41
				</div>
				<div class="mx-auto h-12 max-w-sm rounded-2xl border border-white/10 bg-white/5"></div>
				<div class="grid grid-cols-4 gap-3">
					{#each Array.from({ length: 8 }) as _, i (i)}
						<div class="aspect-square rounded-xl border border-white/10 bg-white/[0.06]"></div>
					{/each}
				</div>
				<p class="pt-6 text-center text-sm text-white/60">
					Design the page you see every time you open a new tab.
				</p>
			</div>
		</div>
	</aside>
</div>
