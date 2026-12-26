<script lang="ts">
	import type { EditorState, Viewport } from '../editor-state.svelte.ts';
	import type { Autosave } from '../autosave.svelte.ts';
	import type { Homepage } from '#lib/types/api.ts';
	import SaveStatus from './SaveStatus.svelte';
	import StatusBadge from '#lib/components/dashboard/StatusBadge.svelte';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.ts';
	import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import Undo from '@lucide/svelte/icons/undo-2';
	import Redo from '@lucide/svelte/icons/redo-2';
	import Monitor from '@lucide/svelte/icons/monitor';
	import Tablet from '@lucide/svelte/icons/tablet';
	import Smartphone from '@lucide/svelte/icons/smartphone';
	import Eye from '@lucide/svelte/icons/eye';
	import PencilRuler from '@lucide/svelte/icons/pencil-ruler';
	import History from '@lucide/svelte/icons/history';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import CloudOff from '@lucide/svelte/icons/cloud-off';
	import Save from '@lucide/svelte/icons/save';
	import PanelLeft from '@lucide/svelte/icons/panel-left';
	import PanelRight from '@lucide/svelte/icons/panel-right';

	interface Props {
		editor: EditorState;
		autosave: Autosave;
		homepage: Homepage;
		publishing: boolean;
		onpublish: () => void;
		onunpublish: () => void;
		onversions: () => void;
		ontogglelibrary: () => void;
		ontoggleinspector: () => void;
	}
	let {
		editor,
		autosave,
		homepage,
		publishing,
		onpublish,
		onunpublish,
		onversions,
		ontogglelibrary,
		ontoggleinspector
	}: Props = $props();
	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	const mod = isMac ? '⌘' : 'Ctrl+';
	const VIEWPORTS: { v: Viewport; icon: typeof Monitor; label: string }[] = [
		{ v: 'desktop', icon: Monitor, label: 'Desktop' },
		{ v: 'tablet', icon: Tablet, label: 'Tablet' },
		{ v: 'mobile', icon: Smartphone, label: 'Mobile' }
	];
	const unpublishedChanges = $derived(
		homepage.status === 'published' && homepage.published_revision !== autosave.revision
	);
</script>

<Tooltip.Provider delayDuration={300}>
	<header class="flex h-14 items-center gap-2 border-b bg-background px-2 sm:px-3">
		<Button href="/homepages" variant="ghost" size="icon-sm" aria-label="Back to homepages">
			<ArrowLeft />
		</Button>
		<Button
			variant="ghost"
			size="icon-sm"
			class="lg:hidden"
			aria-label="Toggle component library"
			onclick={ontogglelibrary}
		>
			<PanelLeft />
		</Button>
		<div class="min-w-0">
			<h1 class="truncate text-sm font-semibold">{editor.doc.metadata.name || homepage.name}</h1>
			<div class="flex items-center gap-2">
				<SaveStatus {autosave} />
				<span class="hidden sm:inline">
					<StatusBadge status={homepage.status} {unpublishedChanges} />
				</span>
			</div>
		</div>
		<div class="flex-1"></div>

		<div class="hidden items-center gap-0.5 sm:flex">
			<Tooltip.Root>
				<Tooltip.Trigger
					class={buttonVariants({ variant: 'ghost', size: 'icon-sm' })}
					aria-label="Undo ({mod}Z)"
					disabled={!editor.canUndo}
					onclick={() => editor.undo()}
				>
					<Undo />
				</Tooltip.Trigger>
				<Tooltip.Content>Undo ({mod}Z)</Tooltip.Content>
			</Tooltip.Root>
			<Tooltip.Root>
				<Tooltip.Trigger
					class={buttonVariants({ variant: 'ghost', size: 'icon-sm' })}
					aria-label="Redo ({mod}Shift+Z)"
					disabled={!editor.canRedo}
					onclick={() => editor.redo()}
				>
					<Redo />
				</Tooltip.Trigger>
				<Tooltip.Content>Redo ({mod}Shift+Z)</Tooltip.Content>
			</Tooltip.Root>
		</div>

		<div
			class="hidden items-center rounded-lg bg-muted p-0.5 md:flex"
			role="radiogroup"
			aria-label="Preview size"
		>
			{#each VIEWPORTS as vp (vp.v)}
				{const Icon = $derived(vp.icon)}
				<button
					type="button"
					role="radio"
					aria-checked={editor.viewport === vp.v}
					aria-label={vp.label}
					title={vp.label}
					class={[
						'grid size-7 place-items-center rounded-md',
						editor.viewport === vp.v
							? 'bg-background shadow-sm'
							: 'text-muted-foreground hover:text-foreground'
					]}
					onclick={() => (editor.viewport = vp.v)}
				>
					<Icon class="size-4" />
				</button>
			{/each}
		</div>

		<Button
			variant={editor.previewMode ? 'secondary' : 'ghost'}
			size="sm"
			aria-pressed={editor.previewMode}
			onclick={() => ((editor.previewMode = !editor.previewMode), editor.select(null))}
		>
			{#if editor.previewMode}<PencilRuler /> <span class="hidden sm:inline">Edit</span>{:else}<Eye
				/> <span class="hidden sm:inline">Preview</span>{/if}
		</Button>
		<Button
			variant="ghost"
			size="icon-sm"
			aria-label="Version history"
			title="Version history"
			onclick={onversions}
		>
			<History />
		</Button>
		<Button
			variant="ghost"
			size="icon-sm"
			class="hidden sm:inline-flex"
			aria-label="Save now ({mod}S)"
			title="Save now ({mod}S)"
			onclick={() => autosave.flush()}
		>
			<Save />
		</Button>

		<div class="flex">
			<Button
				size="sm"
				class="rounded-r-none"
				disabled={publishing ||
					autosave.status === 'invalid' ||
					autosave.status === 'conflict' ||
					homepage.status === 'archived'}
				onclick={onpublish}
			>
				{publishing
					? 'Publishing…'
					: homepage.status === 'published'
						? unpublishedChanges
							? 'Publish changes'
							: 'Published'
						: 'Publish'}
			</Button>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger
					class={[
						buttonVariants({ size: 'sm' }),
						'rounded-l-none border-l border-l-white/20 px-1.5'
					]}
					aria-label="More publishing options"
				>
					<ChevronDown />
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end">
					<DropdownMenu.Item
						onSelect={() => window.open(`/editor/${homepage.id}/preview`, '_blank', 'noopener')}
					>
						<ExternalLink /> Open draft preview
					</DropdownMenu.Item>
					{#if homepage.status === 'published'}
						<DropdownMenu.Item onSelect={onunpublish}><CloudOff /> Unpublish</DropdownMenu.Item>
					{/if}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
		<Button
			variant="ghost"
			size="icon-sm"
			class="lg:hidden"
			aria-label="Toggle properties panel"
			onclick={ontoggleinspector}
		>
			<PanelRight />
		</Button>
	</header>
</Tooltip.Provider>
