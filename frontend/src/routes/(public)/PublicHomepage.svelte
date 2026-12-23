<script lang="ts">
	import HomepageRenderer from '#lib/renderer/HomepageRenderer.svelte';
	import type { HomepageConfig, Background } from '#lib/schemas/config.ts';
	import type { PublicHomepage } from '#lib/types/api.ts';
	import type { RenderContext } from '#lib/widgets/context.ts';

	interface Props {
		homepage: Omit<PublicHomepage, 'configuration'> & { configuration: HomepageConfig };
		context: RenderContext;
		canonical: string;
	}
	let { homepage, context, canonical }: Props = $props();
	const description = $derived(
		homepage.description ?? `${homepage.owner.display_name}'s homepage on Homepaginator.`
	);
	const bg = $derived<Background>(homepage.configuration.theme.background);
</script>

<svelte:head>
	<title>{homepage.name}</title>
	<script src="/public-enhance.js" defer></script>
	<meta name="description" content={description} />
	{#if homepage.indexable}
		<link rel="canonical" href={canonical} />
	{:else}
		<meta name="robots" content="noindex, nofollow" />
	{/if}
	<meta property="og:title" content={homepage.name} />
	<meta property="og:description" content={description} />
	<meta property="og:type" content="website" />
	{#if bg.type === 'image'}
		<link
			rel="preload"
			as="image"
			fetchpriority="high"
			imagesrcset="{context.assetOrigin}/assets/{bg.asset_id}/w/640 640w, {context.assetOrigin}/assets/{bg.asset_id}/w/1280 1280w, {context.assetOrigin}/assets/{bg.asset_id} 2560w"
			imagesizes="100vw"
		/>
	{/if}
</svelte:head>

<HomepageRenderer config={homepage.configuration} {context} />
