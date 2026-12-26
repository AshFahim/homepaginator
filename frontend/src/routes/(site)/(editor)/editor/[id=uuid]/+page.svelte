<script lang="ts">
	import Editor from '#lib/editor/Editor.svelte';
	import type { PageProps } from './$types';
	let { data }: PageProps = $props();
</script>

<svelte:head>
	<title>{data.homepage.name} · Editor · Homepaginator</title>
	<meta name="robots" content="noindex" />
</svelte:head>

{#key data.homepage.id}
	<Editor
		homepage={data.homepage}
		config={data.config}
		revision={data.revision}
		user={data.user}
		baseContext={data.baseContext}
	/>
{/key}
