<script lang="ts">
	import PublicHomepage from '../../PublicHomepage.svelte';
	import type { PageProps } from './$types';
	let { data }: PageProps = $props();
</script>

<PublicHomepage homepage={data.homepage} context={data.context} canonical={data.canonical} />
