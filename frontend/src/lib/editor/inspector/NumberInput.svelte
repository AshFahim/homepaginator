<script lang="ts">
	import { inputClass } from './controls.svelte.ts';
	interface Props {
		id: string;
		value: number | undefined;
		min: number;
		max: number;
		step?: number;
		unit?: string;
		optional?: boolean;
		onchange: (v: number | undefined) => void;
	}
	let { id, value, min, max, step = 1, unit, optional = false, onchange }: Props = $props();
	let text = $derived(value === undefined ? '' : String(value));
	function commit() {
		if (text.trim() === '') {
			if (optional) onchange(undefined);
			return;
		}
		const n = Number(text);
		if (Number.isFinite(n)) onchange(Math.min(max, Math.max(min, Math.round(n / step) * step)));
	}
</script>

<div class="flex items-center gap-2">
	<input
		type="range"
		{min}
		{max}
		{step}
		value={value ?? min}
		class="min-w-0 flex-1 accent-primary"
		aria-label="Adjust"
		oninput={(e) => onchange(Number(e.currentTarget.value))}
	/>
	<div class="relative w-20 shrink-0">
		<input
			{id}
			class={inputClass}
			type="number"
			{min}
			{max}
			{step}
			bind:value={text}
			onchange={commit}
			placeholder={optional ? 'Auto' : ''}
		/>
		{#if unit}<span
				class="pointer-events-none absolute top-1/2 right-6 -translate-y-1/2 text-[10px] text-muted-foreground"
			>
				{unit}
			</span>{/if}
	</div>
</div>
