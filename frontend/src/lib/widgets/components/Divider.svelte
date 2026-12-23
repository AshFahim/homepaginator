<script lang="ts">
	import type { z } from 'zod';
	import type { dividerProps } from '#lib/schemas/config.ts';
	let { properties: p }: { properties: z.infer<typeof dividerProps> } = $props();
</script>

<hr
	class="hp-divider"
	style:border-top-style={p.style}
	style:border-top-width="{Math.min(4, Math.max(1, p.thickness))}px"
/>

<style>
	.hp-divider {
		margin: 0.5rem 0;
		border: 0;
		border-top-color: var(--hp-border);
	}
</style>
