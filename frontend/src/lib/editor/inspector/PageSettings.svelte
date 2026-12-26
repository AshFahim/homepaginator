<script lang="ts">
	import type { EditorState } from '../editor-state.svelte.ts';
	import type { Background, Theme } from '#lib/schemas/config.ts';
	import { FONTS } from '#lib/schemas/config.ts';
	import { FONT_LABELS } from '#lib/themes/fonts.ts';
	import { baseBackground, contrastRatio, themeVars } from '#lib/themes/theme.ts';
	import { PUBLIC_ASSET_ORIGIN } from '$app/env/public';
	import Row from './Row.svelte';
	import ColorInput from './ColorInput.svelte';
	import NumberInput from './NumberInput.svelte';
	import AssetPicker from './AssetPicker.svelte';
	import { inputClass } from './controls.svelte.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import Plus from '@lucide/svelte/icons/plus';
	import X from '@lucide/svelte/icons/x';

	let { editor }: { editor: EditorState } = $props();
	const doc = $derived(editor.doc);
	const theme = $derived(doc.theme);
	const bg = $derived(theme.background);
	let assetOpen = $state(false);

	const setTheme = (patch: Partial<Theme>, key: string) =>
		editor.dispatch(
			{ kind: 'update_theme', patch },
			{ label: 'Edit theme', coalesceKey: `theme:${key}` }
		);
	const setBg = (next: Background, key: string) => setTheme({ background: next }, `bg.${key}`);
	const textColor = $derived(themeVars(theme)['--hp-text']);
	const contrast = $derived(contrastRatio(textColor, baseBackground(theme)));
	const accentContrast = $derived(contrastRatio(theme.accent, baseBackground(theme)));

	function switchBg(type: Background['type']) {
		if (type === bg.type) return;
		if (type === 'solid')
			setBg(
				{ type: 'solid', value: bg.type === 'gradient' ? bg.stops[0].color : '#101218' },
				'type'
			);
		else if (type === 'gradient')
			setBg(
				{
					type: 'gradient',
					angle: 160,
					stops: [
						{ color: bg.type === 'solid' ? bg.value : '#101218', at: 0 },
						{ color: '#26305c', at: 100 }
					]
				},
				'type'
			);
		else assetOpen = true;
	}
	const setMeta = (patch: { name?: string; description?: string }, key: string) =>
		editor.dispatch(
			{ kind: 'update_page', patch: { metadata: patch } },
			{ label: 'Edit page', coalesceKey: `meta:${key}` }
		);
	const setLayout = (patch: Partial<typeof doc.layout>, key: string) =>
		editor.dispatch(
			{ kind: 'update_page', patch: { layout: patch } },
			{ label: 'Edit layout', coalesceKey: `layout:${key}` }
		);
</script>

<div class="grid gap-4">
	<section class="grid gap-3" aria-labelledby="ps-page">
		<h3 id="ps-page" class="text-xs font-semibold tracking-wider uppercase">Page</h3>
		<Row label="Page title" id="ps-name">
			<input
				id="ps-name"
				class={inputClass}
				maxlength="100"
				value={doc.metadata.name}
				oninput={(e) => setMeta({ name: e.currentTarget.value }, 'name')}
				aria-invalid={!doc.metadata.name.trim()}
			/>
		</Row>
		<Row label="Description" id="ps-desc" hint="Shown in search results and link previews.">
			<textarea
				id="ps-desc"
				class="{inputClass} h-16 py-1"
				maxlength="500"
				value={doc.metadata.description ?? ''}
				oninput={(e) => setMeta({ description: e.currentTarget.value || undefined }, 'desc')}
			></textarea>
		</Row>
	</section>

	<section class="grid gap-3" aria-labelledby="ps-theme">
		<h3 id="ps-theme" class="text-xs font-semibold tracking-wider uppercase">Theme</h3>
		<Row label="Mode" id="ps-mode">
			<select
				id="ps-mode"
				class={inputClass}
				value={theme.mode}
				onchange={(e) => setTheme({ mode: e.currentTarget.value as Theme['mode'] }, 'mode')}
			>
				<option value="dark">Dark</option><option value="light">Light</option><option
					value="system"
				>
					Match visitor's system
				</option>
			</select>
		</Row>
		<Row label="Background" id="ps-bgtype">
			<div
				class="grid grid-cols-3 gap-1 rounded-md bg-muted p-0.5"
				role="radiogroup"
				aria-label="Background type"
				id="ps-bgtype"
			>
				{#each [['solid', 'Color'], ['gradient', 'Gradient'], ['image', 'Image']] as const as [t, label] (t)}
					<button
						type="button"
						role="radio"
						aria-checked={bg.type === t}
						class={[
							'rounded px-2 py-1 text-xs',
							bg.type === t ? 'bg-background shadow-sm' : 'text-muted-foreground'
						]}
						onclick={() => switchBg(t)}
					>
						{label}
					</button>
				{/each}
			</div>
		</Row>
		{#if bg.type === 'solid'}
			<Row label="Color" id="ps-bgc">
				<ColorInput
					id="ps-bgc"
					value={bg.value}
					onchange={(v) => v && setBg({ ...bg, value: v }, 'value')}
				/>
			</Row>
		{:else if bg.type === 'gradient'}
			<Row label="Angle" id="ps-angle">
				<NumberInput
					id="ps-angle"
					value={bg.angle}
					min={0}
					max={360}
					unit="°"
					onchange={(v) => setBg({ ...bg, angle: v ?? 0 }, 'angle')}
				/>
			</Row>
			{#each bg.stops as stop, i (i)}
				<div class="flex items-end gap-1.5">
					<div class="flex-1">
						<Row label="Color {i + 1}" id="ps-stop-{i}">
							<ColorInput
								id="ps-stop-{i}"
								value={stop.color}
								onchange={(v) =>
									v &&
									setBg(
										{ ...bg, stops: bg.stops.map((s, j) => (j === i ? { ...s, color: v } : s)) },
										`stop${i}`
									)}
							/>
						</Row>
					</div>
					<div class="w-16 shrink-0">
						<input
							class={inputClass}
							type="number"
							min="0"
							max="100"
							aria-label="Position of color {i + 1} (%)"
							value={stop.at}
							onchange={(e) =>
								setBg(
									{
										...bg,
										stops: bg.stops.map((s, j) =>
											j === i
												? { ...s, at: Math.min(100, Math.max(0, Number(e.currentTarget.value))) }
												: s
										)
									},
									`at${i}`
								)}
						/>
					</div>
					<Button
						variant="ghost"
						size="icon-sm"
						aria-label="Remove color {i + 1}"
						disabled={bg.stops.length <= 2}
						onclick={() => setBg({ ...bg, stops: bg.stops.filter((_, j) => j !== i) }, 'remove')}
					>
						<X />
					</Button>
				</div>
			{/each}
			<Button
				variant="outline"
				size="sm"
				disabled={bg.stops.length >= 5}
				onclick={() => setBg({ ...bg, stops: [...bg.stops, { color: '#7c9cff', at: 100 }] }, 'add')}
			>
				<Plus /> Add color
			</Button>
		{:else}
			<button
				type="button"
				class="aspect-video w-full overflow-hidden rounded-md bg-muted"
				onclick={() => (assetOpen = true)}
				aria-label="Change background image"
			>
				<img
					src="{PUBLIC_ASSET_ORIGIN}/assets/{bg.asset_id}/w/640"
					alt=""
					class="size-full object-cover"
				/>
			</button>
			<div class="grid grid-cols-2 gap-2">
				<Row label="Position" id="ps-pos">
					<select
						id="ps-pos"
						class={inputClass}
						value={bg.position}
						onchange={(e) =>
							setBg({ ...bg, position: e.currentTarget.value as typeof bg.position }, 'pos')}
					>
						{#each ['center', 'top', 'bottom', 'left', 'right'] as p (p)}<option value={p}>
								{p}
							</option>{/each}
					</select>
				</Row>
				<Row label="Size" id="ps-size">
					<select
						id="ps-size"
						class={inputClass}
						value={bg.size}
						onchange={(e) =>
							setBg({ ...bg, size: e.currentTarget.value as typeof bg.size }, 'size')}
					>
						<option value="cover">Cover</option><option value="contain">Contain</option>
					</select>
				</Row>
			</div>
			<Row label="Blur" id="ps-blur">
				<NumberInput
					id="ps-blur"
					value={bg.blur}
					min={0}
					max={20}
					unit="px"
					onchange={(v) => setBg({ ...bg, blur: v ?? 0 }, 'blur')}
				/>
			</Row>
			<Row label="Overlay" id="ps-ov">
				<ColorInput
					id="ps-ov"
					value={bg.overlay?.color}
					optional
					onchange={(v) =>
						setBg(
							{ ...bg, overlay: v ? { color: v, opacity: bg.overlay?.opacity ?? 0.4 } : undefined },
							'ov'
						)}
				/>
			</Row>
			{#if bg.overlay}
				<Row label="Overlay opacity" id="ps-ovo">
					<NumberInput
						id="ps-ovo"
						value={Math.round(bg.overlay.opacity * 100)}
						min={0}
						max={100}
						unit="%"
						onchange={(v) =>
							bg.overlay &&
							setBg({ ...bg, overlay: { ...bg.overlay, opacity: (v ?? 0) / 100 } }, 'ovo')}
					/>
				</Row>
			{/if}
		{/if}
		<Row label="Accent color" id="ps-accent">
			<ColorInput
				id="ps-accent"
				value={theme.accent}
				onchange={(v) => v && setTheme({ accent: v }, 'accent')}
			/>
		</Row>
		<Row label="Text color" id="ps-text">
			<ColorInput
				id="ps-text"
				value={theme.text_color}
				optional
				onchange={(v) => setTheme({ text_color: v }, 'text')}
			/>
		</Row>
		{#if bg.type !== 'image' && (contrast < 4.5 || accentContrast < 3)}
			<p class="flex gap-2 rounded-md bg-warning/15 p-2 text-xs text-foreground" role="status">
				<TriangleAlert class="size-4 shrink-0 text-warning" aria-hidden="true" />
				{contrast < 4.5
					? `Text contrast is ${contrast.toFixed(1)}:1 (aim for 4.5:1).`
					: `Accent contrast is ${accentContrast.toFixed(1)}:1 (aim for 3:1).`} Some visitors may find
				it hard to read.
			</p>
		{/if}
		<Row label="Font" id="ps-font">
			<select
				id="ps-font"
				class={inputClass}
				value={theme.font_family}
				onchange={(e) => setTheme({ font_family: e.currentTarget.value }, 'font')}
			>
				{#each FONTS as f (f)}<option value={f}>{FONT_LABELS[f]}</option>{/each}
			</select>
		</Row>
		<Row label="Corner radius" id="ps-radius">
			<NumberInput
				id="ps-radius"
				value={theme.radius}
				min={0}
				max={32}
				unit="px"
				onchange={(v) => setTheme({ radius: v ?? 0 }, 'radius')}
			/>
		</Row>
	</section>

	<section class="grid gap-3" aria-labelledby="ps-layout">
		<h3 id="ps-layout" class="text-xs font-semibold tracking-wider uppercase">Layout</h3>
		<Row label="Arrangement" id="ps-ltype">
			<select
				id="ps-ltype"
				class={inputClass}
				value={doc.layout.type}
				onchange={(e) => setLayout({ type: e.currentTarget.value as 'grid' | 'stack' }, 'type')}
			>
				<option value="stack">Stacked sections</option><option value="grid">
					Two-column grid on wide screens
				</option>
			</select>
		</Row>
		<Row label="Max width" id="ps-mw">
			<NumberInput
				id="ps-mw"
				value={doc.layout.max_width}
				min={320}
				max={3840}
				step={10}
				unit="px"
				onchange={(v) => setLayout({ max_width: v ?? 1040 }, 'mw')}
			/>
		</Row>
		<Row label="Section spacing" id="ps-gap">
			<NumberInput
				id="ps-gap"
				value={doc.layout.gap}
				min={0}
				max={96}
				unit="px"
				onchange={(v) => setLayout({ gap: v ?? 0 }, 'gap')}
			/>
		</Row>
	</section>
</div>

<AssetPicker
	bind:open={assetOpen}
	title="Choose a background image"
	selected={bg.type === 'image' ? bg.asset_id : null}
	onpick={(a) =>
		setBg(
			{
				type: 'image',
				asset_id: a.id,
				position: bg.type === 'image' ? bg.position : 'center',
				size: bg.type === 'image' ? bg.size : 'cover',
				blur: bg.type === 'image' ? bg.blur : 0,
				overlay: bg.type === 'image' ? bg.overlay : { color: '#000000', opacity: 0.35 }
			},
			'image'
		)}
/>
