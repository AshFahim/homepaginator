<script lang="ts">
	import { validateUrl } from '#lib/schemas/config.ts';
	import { inputClass } from './controls.svelte.ts';

	/** Keeps a local draft; only valid http(s) URLs are committed to the document. */
	let { id, value, onchange }: { id: string; value: string; onchange: (v: string) => void } =
		$props();
	let draft = $state('');
	let error = $state<string | null>(null);
	$effect(() => {
		draft = value;
		error = null;
	});
	function commit() {
		const raw = /^[a-z][a-z0-9+.-]*:/i.test(draft.trim()) ? draft : `https://${draft.trim()}`;
		const r = validateUrl(raw);
		if ('url' in r) {
			error = null;
			if (r.url !== value) onchange(r.url);
		} else error = r.message;
	}
	const host = $derived.by(() => {
		try {
			return new URL(value).hostname;
		} catch {
			return '';
		}
	});
</script>

<input
	{id}
	class={inputClass}
	type="url"
	inputmode="url"
	bind:value={draft}
	onblur={commit}
	onkeydown={(e) => e.key === 'Enter' && commit()}
	aria-invalid={!!error}
	aria-describedby={error ? `${id}-urlerr` : undefined}
	spellcheck="false"
/>
{#if error}<p id="{id}-urlerr" class="text-xs text-destructive" role="alert">
		{error}
	</p>{:else if host}<p class="text-[11px] text-muted-foreground">Opens {host}</p>{/if}
