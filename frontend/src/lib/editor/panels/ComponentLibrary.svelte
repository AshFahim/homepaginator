<script lang="ts">
	import { PALETTE, PLACEHOLDER_ASSET, type PaletteEntry } from '../registry.ts';
	import { zone, type DndItem } from '../dnd.ts';
	import { insertionTarget } from '../insert.ts';
	import { countType, isSection, newId } from '../doc.ts';
	import type { EditorState } from '../editor-state.svelte.ts';
	import type { PendingInsert } from '../dnd.ts';
	import { REGISTRY } from '#lib/widgets/registry.ts';
	import { TRIGGERS, type DndEvent } from 'svelte-dnd-action';
	import { Input } from '#lib/components/ui/input/index.ts';
	import Plus from '@lucide/svelte/icons/plus';
	import type { ComponentType } from '#lib/schemas/config.ts';

	let { editor, onNeedsAsset }: { editor: EditorState; onNeedsAsset: (p: PendingInsert) => void } =
		$props();
	let query = $state('');

	const CATEGORIES = [
		{ key: 'layout', label: 'Layout' },
		{ key: 'links', label: 'Links' },
		{ key: 'widgets', label: 'Widgets' },
		{ key: 'advanced', label: 'Advanced' }
	] as const;

	function make(entry: PaletteEntry): DndItem {
		const node = entry.create();
		// Drag ids are throwaway; dropped nodes get fresh ids again.
		const item: DndItem = { ...node, id: newId('palette'), __palette: entry.id };
		return item;
	}

	function limitReached(entry: PaletteEntry): boolean {
		const max = REGISTRY[entry.type as ComponentType]?.maxPerPage;
		return max !== undefined && countType(editor.doc, entry.type as ComponentType) >= max;
	}

	const visible = $derived(
		PALETTE.filter(
			(e) => !query || `${e.label} ${e.description}`.toLowerCase().includes(query.toLowerCase())
		)
	);

	// One drag zone per category. Shortcuts use the "shortcut" zone type; everything else "block".
	let zones = $state<Record<string, DndItem[]>>({});
	$effect(() => {
		const next: Record<string, DndItem[]> = {};
		for (const c of CATEGORIES) next[c.key] = visible.filter((e) => e.category === c.key).map(make);
		zones = next;
	});

	function add(entry: PaletteEntry) {
		if (limitReached(entry)) return;
		const node = entry.create();
		const target = insertionTarget(editor.doc, editor.selectedId, node);
		if (
			!isSection(node) &&
			node.type === 'image' &&
			node.properties.asset_id === PLACEHOLDER_ASSET
		) {
			onNeedsAsset({ node, ...target });
			return;
		}
		if (editor.dispatch({ kind: 'insert', node, ...target }, { label: 'Add component' })) {
			editor.announce(`Added ${entry.label}`);
		}
	}

	function onPaletteDnd(category: string, e: CustomEvent<DndEvent<DndItem>>) {
		const { items, info } = e.detail;
		if (e.type === 'consider' && info.trigger === TRIGGERS.DRAG_STARTED) {
			// Copy-on-drag: keep the palette full by regenerating a fresh tile for the dragged entry.
			const idx = zones[category].findIndex((i) => i.id === info.id);
			const fresh = items.slice();
			const entry = PALETTE.find((p) => p.id === zones[category][idx]?.__palette);
			if (entry && idx >= 0) fresh.splice(idx, 0, make(entry));
			zones = { ...zones, [category]: fresh.filter((i) => i.id !== info.id) };
			editor.dragging = true;
			return;
		}
		if (e.type === 'finalize') {
			zones = { ...zones, [category]: visible.filter((x) => x.category === category).map(make) };
			if (!Object.keys(editor.dndOverrides).length) editor.dragging = false;
		}
	}

	const entryOf = (item: DndItem) => PALETTE.find((p) => p.id === item.__palette);
</script>

<div class="flex h-full flex-col">
	<div class="border-b p-3">
		<h2 class="mb-2 text-sm font-semibold">Components</h2>
		<Input
			type="search"
			placeholder="Search components"
			bind:value={query}
			aria-label="Search components"
			class="h-8"
		/>
	</div>
	<div class="flex-1 space-y-4 overflow-y-auto p-3">
		{#each CATEGORIES as c (c.key)}
			{#if zones[c.key]?.length}
				<section aria-labelledby="pal-{c.key}">
					<h3
						id="pal-{c.key}"
						class="mb-1.5 text-[11px] font-semibold tracking-wider text-muted-foreground uppercase"
					>
						{c.label}
					</h3>
					<div
						class="grid grid-cols-2 gap-1.5"
						{@attach zone(() => ({
							items: zones[c.key],
							type: c.key === 'links' ? 'shortcut' : 'block',
							label: c.key
						}))}
						onconsider={(e) => onPaletteDnd(c.key, e)}
						onfinalize={(e) => onPaletteDnd(c.key, e)}
					>
						{#each zones[c.key] as item (item.id)}
							{const entry = $derived(entryOf(item))}
							{#if entry}
								{const Icon = $derived(entry.icon)}
								<div
									class={[
										'group relative flex cursor-grab flex-col gap-1 rounded-lg border bg-card p-2 text-left shadow-xs transition-colors hover:border-primary/50 active:cursor-grabbing',
										{ 'pointer-events-none opacity-50': limitReached(entry) }
									]}
									title={limitReached(entry)
										? 'Limit reached for this page'
										: `${entry.description}. Drag onto the page or press +.`}
								>
									<Icon class="size-4 text-primary" aria-hidden="true" />
									<span class="text-xs leading-tight font-medium">{entry.label}</span>
									<button
										type="button"
										class="absolute top-1 right-1 grid size-6 place-items-center rounded-md opacity-60 group-hover:opacity-100 hover:bg-muted focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
										aria-label="Add {entry.label}"
										disabled={limitReached(entry)}
										onclick={() => add(entry)}
										onpointerdown={(e) => e.stopPropagation()}
										onmousedown={(e) => e.stopPropagation()}
									>
										<Plus class="size-3.5" />
									</button>
								</div>
							{/if}
						{/each}
					</div>
				</section>
			{/if}
		{/each}
		{#if !visible.length}<p class="text-sm text-muted-foreground">
				No components match “{query}”.
			</p>{/if}
		<p class="border-t pt-3 text-xs leading-relaxed text-muted-foreground">
			Tip: select a section, then press <kbd class="rounded bg-muted px-1">+</kbd> to add inside it.
			Use <kbd class="rounded bg-muted px-1">Alt</kbd>+<kbd class="rounded bg-muted px-1">↑↓</kbd> to
			move the selection.
		</p>
	</div>
</div>
