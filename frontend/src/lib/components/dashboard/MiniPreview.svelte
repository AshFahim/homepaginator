<script lang="ts">
	import HomepageRenderer from '#lib/renderer/HomepageRenderer.svelte';
	import type { HomepageConfig } from '#lib/schemas/config.ts';
	import type { RenderContext } from '#lib/widgets/context.ts';

	/** Scaled, non-interactive render of a configuration (template thumbnails). */
	let { config, context }: { config: HomepageConfig; context: RenderContext } = $props();
</script>

<div class="relative aspect-[16/10] overflow-hidden" aria-hidden="true">
	<div
		class="pointer-events-none absolute top-0 left-0 h-[400%] w-[400%] origin-top-left scale-[0.25] [&>.hp-root]:min-h-full"
		inert
	>
		<HomepageRenderer {config} {context} fill={false} />
	</div>
</div>
