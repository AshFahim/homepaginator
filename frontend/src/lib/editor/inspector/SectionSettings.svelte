<script lang="ts">
	import type { EditorState } from '../editor-state.svelte.ts';
	import type { Section } from '#lib/schemas/config.ts';
	import { Switch } from '#lib/components/ui/switch/index.ts';
	import Row from './Row.svelte';
	import ColorInput from './ColorInput.svelte';
	import NumberInput from './NumberInput.svelte';
	import { inputClass } from './controls.svelte.ts';

	let { editor, section }: { editor: EditorState; section: Section } = $props();
	const id = $derived(section.id);
	const update = (patch: Record<string, unknown>, key: string) =>
		editor.dispatch(
			{ kind: 'update_node', id, patch },
			{ label: 'Edit section', coalesceKey: `${id}:${key}` }
		);
	const style = $derived(section.style ?? { padding: 0, radius: 0, border: false });
	const setStyle = (patch: Partial<NonNullable<Section['style']>>, key: string) =>
		update(
			{ style: { padding: 0, radius: 0, border: false, ...section.style, ...patch } },
			`style.${key}`
		);
	const vis = $derived({ desktop: true, tablet: true, mobile: true, ...section.visibility });
	const setVis = (k: 'desktop' | 'tablet' | 'mobile', v: boolean) => {
		const next = { ...vis, [k]: v };
		update({ visibility: next.desktop && next.tablet && next.mobile ? null : next }, 'visibility');
	};
	const layout = $derived(section.type === 'widget' ? null : section.layout);
	const setLayout = (patch: Record<string, unknown>, key: string) =>
		layout && update({ layout: { ...layout, ...patch } }, `layout.${key}`);
	const setResponsive = (bp: 'tablet' | 'mobile', columns: number | undefined) => {
		if (!layout) return;
		const r = {
			...layout.responsive,
			[bp]: columns ? { ...layout.responsive?.[bp], columns } : undefined
		};
		if (!r.tablet) delete r.tablet;
		if (!r.mobile) delete r.mobile;
		setLayout({ responsive: Object.keys(r).length ? r : undefined }, `responsive.${bp}`);
	};
</script>

<div class="grid gap-3">
	<Row label="Section title" id="sec-title-{id}">
		<input
			id="sec-title-{id}"
			class={inputClass}
			maxlength="100"
			placeholder="No title"
			value={section.title ?? ''}
			oninput={(e) => update({ title: e.currentTarget.value || null }, 'title')}
		/>
	</Row>
	{#if layout}
		<Row label="Layout" id="sec-layout-{id}">
			<select
				id="sec-layout-{id}"
				class={inputClass}
				value={layout.type}
				onchange={(e) => setLayout({ type: e.currentTarget.value }, 'type')}
			>
				<option value="grid">Grid</option>
				<option value="horizontal">Horizontal list</option>
				<option value="vertical">Vertical list</option>
			</select>
		</Row>
		{#if layout.type === 'grid'}
			<Row label="Columns" id="sec-cols-{id}">
				<NumberInput
					id="sec-cols-{id}"
					value={layout.columns}
					min={1}
					max={12}
					onchange={(v) => setLayout({ columns: v ?? 1 }, 'columns')}
				/>
			</Row>
			<div class="grid grid-cols-2 gap-2">
				<Row label="Tablet columns" id="sec-tcols-{id}">
					<input
						id="sec-tcols-{id}"
						type="number"
						min="1"
						max="12"
						class={inputClass}
						placeholder="Auto"
						value={layout.responsive?.tablet?.columns ?? ''}
						onchange={(e) =>
							setResponsive(
								'tablet',
								e.currentTarget.value
									? Math.min(12, Math.max(1, Number(e.currentTarget.value)))
									: undefined
							)}
					/>
				</Row>
				<Row label="Mobile columns" id="sec-mcols-{id}">
					<input
						id="sec-mcols-{id}"
						type="number"
						min="1"
						max="12"
						class={inputClass}
						placeholder="Auto"
						value={layout.responsive?.mobile?.columns ?? ''}
						onchange={(e) =>
							setResponsive(
								'mobile',
								e.currentTarget.value
									? Math.min(12, Math.max(1, Number(e.currentTarget.value)))
									: undefined
							)}
					/>
				</Row>
			</div>
		{/if}
		<Row label="Gap" id="sec-gap-{id}">
			<NumberInput
				id="sec-gap-{id}"
				value={layout.gap}
				min={0}
				max={96}
				unit="px"
				onchange={(v) => setLayout({ gap: v ?? 0 }, 'gap')}
			/>
		</Row>
	{/if}
	<details class="rounded-md border p-2" open={!!section.style}>
		<summary class="cursor-pointer text-xs font-medium">Background & spacing</summary>
		<div class="mt-2 grid gap-2">
			<Row label="Background" id="sec-bg-{id}">
				<ColorInput
					id="sec-bg-{id}"
					value={style.background}
					optional
					onchange={(v) => setStyle({ background: v }, 'bg')}
				/>
			</Row>
			<Row label="Padding" id="sec-pad-{id}">
				<NumberInput
					id="sec-pad-{id}"
					value={style.padding}
					min={0}
					max={96}
					unit="px"
					onchange={(v) => setStyle({ padding: v ?? 0 }, 'pad')}
				/>
			</Row>
			<Row label="Corner radius" id="sec-rad-{id}">
				<NumberInput
					id="sec-rad-{id}"
					value={style.radius}
					min={0}
					max={32}
					unit="px"
					onchange={(v) => setStyle({ radius: v ?? 0 }, 'rad')}
				/>
			</Row>
			<div class="flex items-center justify-between">
				<label for="sec-border-{id}" class="text-sm">Border</label><Switch
					id="sec-border-{id}"
					checked={style.border}
					onCheckedChange={(v) => setStyle({ border: v }, 'border')}
				/>
			</div>
		</div>
	</details>
	<fieldset class="grid gap-1.5 rounded-md border p-2">
		<legend class="px-1 text-xs font-medium">Show on</legend>
		{#each ['desktop', 'tablet', 'mobile'] as const as bp (bp)}
			<div class="flex items-center justify-between">
				<label for="vis-{bp}-{id}" class="text-sm capitalize">{bp}</label><Switch
					id="vis-{bp}-{id}"
					checked={vis[bp]}
					onCheckedChange={(v) => setVis(bp, v)}
				/>
			</div>
		{/each}
	</fieldset>
</div>
