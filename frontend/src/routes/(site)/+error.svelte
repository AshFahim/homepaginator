<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.ts';
</script>

<svelte:head><title>{page.status} · Homepaginator</title></svelte:head>

<main class="grid min-h-dvh place-content-center gap-3 p-8 text-center">
	<p class="text-5xl font-semibold text-primary">{page.status}</p>
	<h1 class="text-xl font-semibold">
		{page.status === 404 ? 'Page not found' : 'Something went wrong'}
	</h1>
	<p class="max-w-sm text-sm text-muted-foreground">{page.error?.message}</p>
	<div class="mt-2 flex justify-center gap-2">
		<Button href="/dashboard">Go to dashboard</Button>
		<Button variant="outline" onclick={() => history.back()}>Go back</Button>
	</div>
	{#if page.error?.requestId}<p class="text-xs text-muted-foreground">
			Reference: {page.error.requestId}
		</p>{/if}
</main>
