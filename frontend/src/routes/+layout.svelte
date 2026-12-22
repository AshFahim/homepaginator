<script lang="ts">
	import type { LayoutProps } from './$types';
	// Intentionally bare: public homepages must not load the dashboard's CSS or JS.
	let { children }: LayoutProps = $props();
</script>

{@render children()}
