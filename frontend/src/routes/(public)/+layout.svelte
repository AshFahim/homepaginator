<script lang="ts">
	import type { LayoutProps } from './$types';
	let { children }: LayoutProps = $props();
</script>

{@render children()}

<style>
	:global(html),
	:global(body) {
		margin: 0;
		padding: 0;
	}
</style>
