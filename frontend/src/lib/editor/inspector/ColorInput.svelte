<script lang="ts">
	import { COLOR_RE } from '#lib/schemas/config.ts';
	import { inputClass } from './controls.svelte.ts';

	interface Props {
		id: string;
		value: string | undefined;
		optional?: boolean;
		onchange: (v: string | undefined) => void;
	}
	let { id, value, optional = false, onchange }: Props = $props();
	// Local draft that follows the prop but can be edited (writable $derived).
	let text = $derived(value ?? '');
	const valid = $derived(text === '' ? optional : COLOR_RE.test(text));
	// <input type=color> only accepts #rrggbb.
	const swatch = $derived(
		value && /^#[0-9a-f]{6}$/i.test(value)
			? value
			: value && /^#[0-9a-f]{3}$/i.test(value)
				? '#' + [...value.slice(1)].map((c) => c + c).join('')
				: '#000000'
	);

	function commit() {
		if (text === '' && optional) onchange(undefined);
		else if (COLOR_RE.test(text)) onchange(text);
	}
</script>

<div class="flex items-center gap-1.5">
	<input
		type="color"
		class="size-8 shrink-0 cursor-pointer rounded-md border bg-transparent p-0.5"
		value={swatch}
		aria-label="Pick color"
		oninput={(e) => onchange(e.currentTarget.value)}
	/>
	<input
		{id}
		class={inputClass}
		bind:value={text}
		placeholder={optional ? 'Default' : '#7c9cff'}
		aria-invalid={!valid}
		oninput={commit}
		spellcheck="false"
	/>
	{#if optional && value}
		<button
			type="button"
			class="text-xs text-muted-foreground hover:text-foreground"
			onclick={() => onchange(undefined)}
		>
			Reset
		</button>
	{/if}
</div>
