<script lang="ts">
	import type { EditorState } from '../editor-state.svelte.ts';
	import {
		getNode,
		isSection,
		moveTargets,
		nodeIdAtPointer,
		nodeLabel,
		parentOf,
		PAGE,
		type AnyNode
	} from '../doc.ts';
	import { siblingInfo } from '../commands.ts';
	import { TYPE_LABELS } from '../registry.ts';
	import type { Section } from '#lib/schemas/config.ts';
	import type { Violation } from '#lib/types/api.ts';
	import ComponentFields from '../inspector/ComponentFields.svelte';
	import SectionSettings from '../inspector/SectionSettings.svelte';
	import PageSettings from '../inspector/PageSettings.svelte';
	import Row from '../inspector/Row.svelte';
	import { inputClass } from '../inspector/controls.svelte.ts';
	import { Switch } from '#lib/components/ui/switch/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import Copy from '@lucide/svelte/icons/copy';
	import Trash from '@lucide/svelte/icons/trash-2';
	import CircleAlert from '@lucide/svelte/icons/circle-alert';

	let { editor, violations = [] }: { editor: EditorState; violations?: Violation[] } = $props();

	const node = $derived(editor.selectedId ? getNode(editor.doc, editor.selectedId) : null);
	const parent = $derived(editor.selectedId ? parentOf(editor.doc, editor.selectedId) : null);
	const parentNode = $derived(
		parent && parent.parentId !== PAGE ? getNode(editor.doc, parent.parentId) : null
	);
	/** Widget section that wraps the selected component, if any. */
	const widgetSection = $derived.by(() => {
		if (!node || isSection(node) || !parent || parent.parentId !== PAGE) return null;
		const s = editor.doc.sections[parent.index];
		return s?.type === 'widget' ? s : null;
	});
	const sibling = $derived(editor.selectedId ? siblingInfo(editor.doc, editor.selectedId) : null);
	const targets = $derived(editor.selectedId ? moveTargets(editor.doc, editor.selectedId) : []);
	const nodeViolations = $derived(
		violations.filter((v) => {
			const id = nodeIdAtPointer(editor.doc, v.path);
			return node ? id === node.id : !id;
		})
	);
	const otherViolations = $derived(violations.length - nodeViolations.length);
	const inGrid = $derived(
		!!node &&
			!isSection(node) &&
			parentNode !== null &&
			(parentNode.type === 'content' || parentNode.type === 'shortcut_group') &&
			parentNode.layout.type === 'grid'
	);

	function move(delta: number) {
		if (!editor.selectedId || !sibling) return;
		editor.dispatch(
			{
				kind: 'move',
				id: editor.selectedId,
				toParentId: sibling.parentId,
				toIndex: sibling.index + delta
			},
			{ label: 'Move' }
		);
	}
	function moveTo(target: string) {
		if (!editor.selectedId || !target) return;
		const count = target === PAGE ? editor.doc.sections.length : Infinity;
		if (
			editor.dispatch(
				{ kind: 'move', id: editor.selectedId, toParentId: target, toIndex: count },
				{ label: 'Move' }
			)
		) {
			editor.announce(`Moved to ${target === PAGE ? 'the page' : editor.describe(target)}`);
		}
	}
	function setLayout(patch: Record<string, unknown>) {
		if (!node || isSection(node)) return;
		const next: Record<string, unknown> = { ...node.layout, ...patch };
		for (const k of Object.keys(next)) if (next[k] === undefined) delete next[k];
		editor.dispatch(
			{
				kind: 'update_node',
				id: node.id,
				patch: { layout: Object.keys(next).length ? next : null }
			},
			{ label: 'Edit layout', coalesceKey: `${node.id}:layout` }
		);
	}
	function setVisibility(bp: 'desktop' | 'tablet' | 'mobile', v: boolean) {
		if (!node || isSection(node)) return;
		const vis = { desktop: true, tablet: true, mobile: true, ...node.visibility, [bp]: v };
		editor.dispatch(
			{
				kind: 'update_node',
				id: node.id,
				patch: { visibility: vis.desktop && vis.tablet && vis.mobile ? null : vis }
			},
			{ label: 'Edit visibility' }
		);
	}
	const crumbs = $derived.by(() => {
		const out: { id: string | null; label: string }[] = [{ id: null, label: 'Page' }];
		if (!editor.selectedId) return out;
		const chain: (Section | AnyNode)[] = [];
		let cur: string | null = editor.selectedId;
		for (let i = 0; i < 5 && cur; i++) {
			const n = getNode(editor.doc, cur);
			if (n) chain.unshift(n);
			const p = parentOf(editor.doc, cur);
			cur = p && p.parentId !== PAGE ? p.parentId : null;
		}
		return [...out, ...chain.map((n) => ({ id: n.id, label: nodeLabel(n) }))];
	});
</script>

<div class="flex h-full flex-col">
	<div class="border-b p-3">
		<nav
			aria-label="Selection"
			class="flex flex-wrap items-center gap-0.5 text-xs text-muted-foreground"
		>
			{#each crumbs as c, i (c.id ?? 'page')}
				{#if i > 0}<ChevronRight class="size-3" aria-hidden="true" />{/if}
				<button
					type="button"
					class={[
						'max-w-28 truncate rounded px-1 hover:text-foreground',
						i === crumbs.length - 1 && 'font-medium text-foreground'
					]}
					onclick={() => editor.select(c.id)}
				>
					{c.label}
				</button>
			{/each}
		</nav>
		<h2 class="mt-1 text-sm font-semibold">
			{node ? (TYPE_LABELS[node.type] ?? node.type) : 'Page settings'}
		</h2>
	</div>
	<div class="flex-1 space-y-4 overflow-y-auto p-3">
		{#if nodeViolations.length}
			<div class="rounded-md bg-destructive/10 p-2 text-xs" role="alert">
				{#each nodeViolations as v (v.path + v.code)}<p class="flex gap-1.5 text-destructive">
						<CircleAlert class="size-3.5 shrink-0" />{v.message}
					</p>{/each}
			</div>
		{/if}
		{#if otherViolations > 0 && node}
			<p class="text-xs text-muted-foreground">
				{otherViolations} other problem{otherViolations > 1 ? 's' : ''} on this page —
				<button
					type="button"
					class="text-primary underline"
					onclick={() =>
						editor.select(
							nodeIdAtPointer(
								editor.doc,
								violations.find((v) => !nodeViolations.includes(v))?.path ?? ''
							)
						)}
				>
					show
				</button>
			</p>
		{/if}

		{#if !node}
			<PageSettings {editor} />
		{:else}
			<div class="flex flex-wrap gap-1">
				<Button
					variant="outline"
					size="sm"
					aria-label="Move up"
					disabled={!sibling || sibling.index === 0}
					onclick={() => move(-1)}
				>
					<ArrowUp />
				</Button>
				<Button
					variant="outline"
					size="sm"
					aria-label="Move down"
					disabled={!sibling || sibling.index >= sibling.count - 1}
					onclick={() => move(1)}
				>
					<ArrowDown />
				</Button>
				<Button
					variant="outline"
					size="sm"
					onclick={() =>
						editor.dispatch({ kind: 'duplicate', id: node.id }, { label: 'Duplicate' })}
				>
					<Copy /> Duplicate
				</Button>
				<Button
					variant="outline"
					size="sm"
					class="text-destructive"
					onclick={() => editor.dispatch({ kind: 'delete', id: node.id }, { label: 'Delete' })}
				>
					<Trash /> Delete
				</Button>
			</div>
			{#if targets.length}
				<Row label="Move to" id="move-to">
					<select
						id="move-to"
						class={inputClass}
						value=""
						onchange={(e) => (moveTo(e.currentTarget.value), (e.currentTarget.value = ''))}
					>
						<option value="">Choose a destination…</option>
						{#each targets.filter((t) => t.id !== parent?.parentId) as t (t.id)}<option
								value={t.id}
							>
								{t.label}
							</option>{/each}
					</select>
				</Row>
			{/if}

			{#if isSection(node)}
				<SectionSettings {editor} section={node} />
			{:else}
				<ComponentFields {editor} {node} />
				{#if inGrid}
					<details class="rounded-md border p-2">
						<summary class="cursor-pointer text-xs font-medium">Size & alignment</summary>
						<div class="mt-2 grid grid-cols-2 gap-2">
							<Row label="Column span" id="span-{node.id}">
								<input
									id="span-{node.id}"
									type="number"
									min="1"
									max="12"
									class={inputClass}
									value={node.layout?.col_span ?? 1}
									onchange={(e) =>
										setLayout({
											col_span: Math.min(12, Math.max(1, Number(e.currentTarget.value) || 1))
										})}
								/>
							</Row>
							<Row label="Align" id="align-{node.id}">
								<select
									id="align-{node.id}"
									class={inputClass}
									value={node.layout?.align ?? ''}
									onchange={(e) => setLayout({ align: e.currentTarget.value || undefined })}
								>
									<option value="">Stretch</option><option value="start">Start</option><option
										value="center"
									>
										Center
									</option><option value="end">End</option>
								</select>
							</Row>
						</div>
					</details>
				{/if}
				<fieldset class="grid gap-1.5 rounded-md border p-2">
					<legend class="px-1 text-xs font-medium">Show on</legend>
					{#each ['desktop', 'tablet', 'mobile'] as const as bp (bp)}
						<div class="flex items-center justify-between">
							<label for="cvis-{bp}" class="text-sm capitalize">{bp}</label>
							<Switch
								id="cvis-{bp}"
								checked={node.visibility?.[bp] ?? true}
								onCheckedChange={(v) => setVisibility(bp, v)}
							/>
						</div>
					{/each}
				</fieldset>
				{#if widgetSection}
					<details class="rounded-md border p-2">
						<summary class="cursor-pointer text-xs font-medium">Section</summary>
						<div class="mt-2"><SectionSettings {editor} section={widgetSection} /></div>
					</details>
				{/if}
			{/if}
		{/if}
	</div>
</div>
