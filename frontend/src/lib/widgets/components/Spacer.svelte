<script lang="ts">
	import type { z } from 'zod';
	import type { spacerProps } from '#lib/schemas/config.ts';
	let { properties: p }: { properties: z.infer<typeof spacerProps> } = $props();
</script>

<div aria-hidden="true" style:height="{Math.min(240, Math.max(4, p.height))}px"></div>
