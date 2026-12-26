<script lang="ts">
	import type { EditorState } from '../editor-state.svelte.ts';
	import type { AnyNode } from '../doc.ts';
	import { FIELDS, PLACEHOLDER_ASSET, type FieldDescriptor } from '../registry.ts';
	import { FONTS, type ShortcutProps } from '#lib/schemas/config.ts';
	import { FONT_LABELS } from '#lib/themes/fonts.ts';
	import { PUBLIC_ASSET_ORIGIN } from '$app/env/public';
	import { Switch } from '#lib/components/ui/switch/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import Row from './Row.svelte';
	import ColorInput from './ColorInput.svelte';
	import NumberInput from './NumberInput.svelte';
	import UrlInput from './UrlInput.svelte';
	import IconPicker from './IconPicker.svelte';
	import AssetPicker from './AssetPicker.svelte';
	import CustomHtmlEditor from './CustomHtmlEditor.svelte';
	import { CITY_PRESETS, COMMON_TIMEZONES, inputClass } from './controls.svelte.ts';
	import Plus from '@lucide/svelte/icons/plus';
	import X from '@lucide/svelte/icons/x';
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';

	let { editor, node }: { editor: EditorState; node: AnyNode } = $props();
	const p = $derived(node.properties as Record<string, unknown>);
	const fields = $derived(FIELDS[node.type] ?? []);
	let assetOpen = $state(false);
	let codeOpen = $state(false);

	function set(key: string, value: unknown) {
		editor.dispatch(
			{ kind: 'update_props', id: node.id, patch: { [key]: value } },
			{ label: 'Edit property', coalesceKey: `${node.id}:${key}` }
		);
	}
	const fid = (f: FieldDescriptor) => `f-${node.id}-${f.key}`;
	type Block = { kind: 'heading' | 'paragraph'; level?: number; text: string };
	const blocks = $derived((p.blocks as Block[] | undefined) ?? []);
	function setBlocks(next: Block[]) {
		set('blocks', next);
	}
	type Typo = { size?: number; weight?: number; font_family?: string; color?: string };
	const typo = (key: string) => (p[key] as Typo | undefined) ?? {};
	function setTypo(key: string, patch: Partial<Typo>) {
		const next: Record<string, unknown> = { ...typo(key), ...patch };
		for (const k of Object.keys(next)) if (next[k] === undefined || next[k] === '') delete next[k];
		set(key, Object.keys(next).length ? next : undefined);
	}
	type Loc = { name: string; latitude: number; longitude: number };
	const loc = $derived((p.location as Loc | undefined) ?? { name: '', latitude: 0, longitude: 0 });
</script>

<div class="grid gap-3">
	{#each fields as f (f.key)}
		{#if f.kind === 'text'}
			<Row label={f.label} id={fid(f)}>
				{#if f.multiline}
					<textarea
						id={fid(f)}
						class="{inputClass} h-20 py-1"
						maxlength={f.max}
						value={(p[f.key] as string) ?? ''}
						oninput={(e) => set(f.key, e.currentTarget.value || (f.required ? '' : undefined))}
					></textarea>
				{:else}
					<input
						id={fid(f)}
						class={inputClass}
						maxlength={f.max}
						placeholder={f.placeholder}
						value={(p[f.key] as string) ?? ''}
						oninput={(e) => set(f.key, e.currentTarget.value || (f.required ? '' : undefined))}
						aria-invalid={f.required && !p[f.key]}
					/>
				{/if}
			</Row>
		{:else if f.kind === 'url'}
			<Row label={f.label} id={fid(f)}>
				<UrlInput id={fid(f)} value={(p[f.key] as string) ?? ''} onchange={(v) => set(f.key, v)} />
			</Row>
		{:else if f.kind === 'color'}
			<Row label={f.label} id={fid(f)}>
				<ColorInput
					id={fid(f)}
					value={p[f.key] as string | undefined}
					optional={f.optional}
					onchange={(v) => set(f.key, v)}
				/>
			</Row>
		{:else if f.kind === 'number'}
			<Row label={f.label} id={fid(f)}>
				<NumberInput
					id={fid(f)}
					value={p[f.key] as number | undefined}
					min={f.min}
					max={f.max}
					step={f.step}
					unit={f.unit}
					optional={f.optional}
					onchange={(v) => set(f.key, v)}
				/>
			</Row>
		{:else if f.kind === 'select'}
			<Row label={f.label} id={fid(f)}>
				<select
					id={fid(f)}
					class={inputClass}
					value={(p[f.key] as string) ?? ''}
					onchange={(e) => set(f.key, e.currentTarget.value || undefined)}
				>
					{#if f.optional}<option value="">Default</option>{/if}
					{#each f.options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
				</select>
			</Row>
		{:else if f.kind === 'toggle'}
			<div class="flex items-center justify-between gap-3">
				<div>
					<label for={fid(f)} class="text-sm">{f.label}</label>
					{#if f.hint}<p class="text-[11px] text-muted-foreground">{f.hint}</p>{/if}
				</div>
				<Switch id={fid(f)} checked={!!p[f.key]} onCheckedChange={(v) => set(f.key, v)} />
			</div>
		{:else if f.kind === 'icon'}
			<Row label={f.label} id={fid(f)}>
				<IconPicker
					value={p[f.key] as ShortcutProps['icon']}
					url={(p.url as string) ?? ''}
					onchange={(v) => set(f.key, v)}
				/>
			</Row>
		{:else if f.kind === 'timezone'}
			<Row label={f.label} id={fid(f)} hint="Leave empty to use the visitor's time zone.">
				<input
					id={fid(f)}
					class={inputClass}
					list="tz-list"
					placeholder="Visitor's time zone"
					value={(p[f.key] as string) ?? ''}
					onchange={(e) => set(f.key, e.currentTarget.value.trim() || undefined)}
				/>
				<datalist id="tz-list">
					{#each COMMON_TIMEZONES as tz (tz)}<option value={tz}></option>{/each}
				</datalist>
			</Row>
		{:else if f.kind === 'asset'}
			{const hasImage = $derived(p[f.key] && p[f.key] !== PLACEHOLDER_ASSET)}
			<Row label={f.label} id={fid(f)}>
				<button
					id={fid(f)}
					type="button"
					class="grid aspect-video w-full place-items-center overflow-hidden rounded-md bg-muted text-xs hover:ring-2 hover:ring-primary/40"
					onclick={() => (assetOpen = true)}
				>
					{#if hasImage}<img
							src="{PUBLIC_ASSET_ORIGIN}/assets/{p[f.key]}/w/640"
							alt=""
							class="size-full object-cover"
						/>{:else}Choose image…{/if}
				</button>
			</Row>
			<AssetPicker
				bind:open={assetOpen}
				selected={p[f.key] as string}
				onpick={(a) => set(f.key, a.id)}
			/>
		{:else if f.kind === 'location'}
			<Row label={f.label} id={fid(f)}>
				<select
					id={fid(f)}
					class={inputClass}
					value=""
					onchange={(e) => {
						const c = CITY_PRESETS.find((x) => x.name === e.currentTarget.value);
						if (c) set('location', { ...c });
					}}
				>
					<option value="">Pick a city…</option>
					{#each CITY_PRESETS as c (c.name)}<option value={c.name}>{c.name}</option>{/each}
				</select>
			</Row>
			<div class="grid grid-cols-3 gap-1.5">
				<input
					class={inputClass}
					aria-label="Location name"
					value={loc.name}
					oninput={(e) => set('location', { ...loc, name: e.currentTarget.value })}
				/>
				<input
					class={inputClass}
					type="number"
					step="0.01"
					min="-90"
					max="90"
					aria-label="Latitude"
					value={loc.latitude}
					onchange={(e) => set('location', { ...loc, latitude: Number(e.currentTarget.value) })}
				/>
				<input
					class={inputClass}
					type="number"
					step="0.01"
					min="-180"
					max="180"
					aria-label="Longitude"
					value={loc.longitude}
					onchange={(e) => set('location', { ...loc, longitude: Number(e.currentTarget.value) })}
				/>
			</div>
		{:else if f.kind === 'typography'}
			<details class="rounded-md border p-2">
				<summary class="cursor-pointer text-xs font-medium">{f.label}</summary>
				<div class="mt-2 grid gap-2">
					<Row label="Size" id="{fid(f)}-size">
						<NumberInput
							id="{fid(f)}-size"
							value={typo(f.key).size}
							min={10}
							max={128}
							unit="px"
							optional
							onchange={(v) => setTypo(f.key, { size: v })}
						/>
					</Row>
					<Row label="Weight" id="{fid(f)}-weight">
						<select
							id="{fid(f)}-weight"
							class={inputClass}
							value={String(typo(f.key).weight ?? '')}
							onchange={(e) =>
								setTypo(f.key, {
									weight: e.currentTarget.value ? Number(e.currentTarget.value) : undefined
								})}
						>
							<option value="">Default</option>
							{#each [300, 400, 500, 600, 700] as w (w)}<option value={String(w)}>
									{w}
								</option>{/each}
						</select>
					</Row>
					<Row label="Font" id="{fid(f)}-font">
						<select
							id="{fid(f)}-font"
							class={inputClass}
							value={typo(f.key).font_family ?? ''}
							onchange={(e) => setTypo(f.key, { font_family: e.currentTarget.value || undefined })}
						>
							<option value="">Page font</option>
							{#each FONTS as font (font)}<option value={font}>{FONT_LABELS[font]}</option>{/each}
						</select>
					</Row>
					<Row label="Color" id="{fid(f)}-color">
						<ColorInput
							id="{fid(f)}-color"
							value={typo(f.key).color}
							optional
							onchange={(v) => setTypo(f.key, { color: v })}
						/>
					</Row>
				</div>
			</details>
		{:else if f.kind === 'blocks'}
			<div class="grid gap-2">
				<span class="text-xs font-medium text-muted-foreground">{f.label}</span>
				{#each blocks as block, i (i)}
					<div class="grid gap-1 rounded-md border p-2">
						<div class="flex items-center gap-1">
							<select
								class="{inputClass} h-7 w-auto"
								aria-label="Block type"
								value={block.kind === 'heading' ? `h${block.level ?? 2}` : 'p'}
								onchange={(e) => {
									const v = e.currentTarget.value;
									setBlocks(
										blocks.map((b, j) =>
											j === i
												? v === 'p'
													? { kind: 'paragraph', text: b.text }
													: { kind: 'heading', level: Number(v.slice(1)), text: b.text }
												: b
										)
									);
								}}
							>
								<option value="h1">Heading 1</option><option value="h2">Heading 2</option><option
									value="h3"
								>
									Heading 3
								</option><option value="p">Paragraph</option>
							</select>
							<span class="flex-1"></span>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label="Move block up"
								disabled={i === 0}
								onclick={() =>
									setBlocks(
										blocks.map((b, j) => (j === i - 1 ? blocks[i] : j === i ? blocks[i - 1] : b))
									)}
							>
								<ArrowUp />
							</Button>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label="Move block down"
								disabled={i === blocks.length - 1}
								onclick={() =>
									setBlocks(
										blocks.map((b, j) => (j === i + 1 ? blocks[i] : j === i ? blocks[i + 1] : b))
									)}
							>
								<ArrowDown />
							</Button>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label="Remove block"
								onclick={() => setBlocks(blocks.filter((_, j) => j !== i))}
							>
								<X />
							</Button>
						</div>
						<textarea
							class="{inputClass} h-16 py-1"
							maxlength="2000"
							aria-label="Block text"
							value={block.text}
							oninput={(e) =>
								setBlocks(
									blocks.map((b, j) => (j === i ? { ...b, text: e.currentTarget.value } : b))
								)}></textarea>
					</div>
				{/each}
				<Button
					variant="outline"
					size="sm"
					disabled={blocks.length >= 50}
					onclick={() => setBlocks([...blocks, { kind: 'paragraph', text: '' }])}
				>
					<Plus /> Add text block
				</Button>
			</div>
		{:else if f.kind === 'code'}
			<Button variant="outline" onclick={() => (codeOpen = true)}>Edit HTML & CSS…</Button>
			<CustomHtmlEditor
				bind:open={codeOpen}
				html={(p.html as string) ?? ''}
				css={(p.css as string) ?? ''}
				onapply={(v) =>
					editor.dispatch(
						{ kind: 'update_props', id: node.id, patch: v },
						{ label: 'Edit custom HTML' }
					)}
			/>
		{/if}
	{/each}
</div>
