<script lang="ts">
	import HomepageRenderer from '#lib/renderer/HomepageRenderer.svelte';
	import type { PageProps } from './$types';
	let { data }: PageProps = $props();
</script>

<svelte:head>
	<title>Preview · {data.config.metadata.name}</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<div
	class="fixed top-3 left-1/2 z-50 flex -translate-x-1/2 items-center gap-3 rounded-full bg-primary px-4 py-1.5 text-xs text-primary-foreground shadow-lg"
>
	<span>Draft preview — visitors can’t see these changes until you publish.</span>
	<a href="/editor/{data.homepage.id}" class="font-semibold underline">Back to editor</a>
</div>
<HomepageRenderer config={data.config} context={data.context} />
