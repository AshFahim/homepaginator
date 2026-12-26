<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate, goto } from '$app/navigation';
	import { EditorState } from './editor-state.svelte.ts';
	import { Autosave } from './autosave.svelte.ts';
	import { recovery, throttledRecovery, type LocalDraft } from './recovery.ts';
	import { siblingInfo } from './commands.ts';
	import { countType, getNode, parentOf, PAGE } from './doc.ts';
	import type { PendingInsert } from './dnd.ts';
	import Toolbar from './panels/Toolbar.svelte';
	import Canvas from './panels/Canvas.svelte';
	import ComponentLibrary from './panels/ComponentLibrary.svelte';
	import Inspector from './panels/Inspector.svelte';
	import PublishDialog from './panels/PublishDialog.svelte';
	import VersionsDialog from './panels/VersionsDialog.svelte';
	import ConflictDialog from './panels/ConflictDialog.svelte';
	import AssetPicker from './inspector/AssetPicker.svelte';
	import { apiClient, homepageApi } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import { homepageConfig, validateConfig, type HomepageConfig } from '#lib/schemas/config.ts';
	import type { Homepage, User } from '#lib/types/api.ts';
	import type { RenderContext } from '#lib/widgets/context.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { toast } from 'svelte-sonner';

	interface Props {
		homepage: Homepage;
		config: HomepageConfig;
		revision: number;
		user: User;
		baseContext: Omit<RenderContext, 'previewToken' | 'revision'>;
	}
	let { homepage: initialHomepage, config, revision, user, baseContext }: Props = $props();

	// svelte-ignore state_referenced_locally
	let homepage = $state(initialHomepage);
	// svelte-ignore state_referenced_locally
	const editor = new EditorState(config);
	// svelte-ignore state_referenced_locally
	const recoveryKey = `homepage:${homepage.id}`;
	// svelte-ignore state_referenced_locally
	const autosave = new Autosave(
		{
			save: (doc, rev) => apiClient.saveConfiguration(homepage.id, doc, rev),
			load: () => apiClient.getConfiguration(homepage.id)
		},
		config,
		revision,
		{ onPersistLocal: throttledRecovery(recoveryKey) }
	);
	editor.onChange((doc) => {
		const local = validateConfig(doc);
		// Structural problems are reported inline; autosave still sends (server is the authority).
		localViolations = local.ok ? [] : local.violations;
		autosave.change(doc);
	});

	let localViolations = $state<{ path: string; code: string; message: string }[]>([]);
	const violations = $derived(autosave.violations.length ? autosave.violations : localViolations);
	let showLibrary = $state(false);
	let showInspector = $state(false);
	let publishing = $state(false);
	let publishedOpen = $state(false);
	let versionsOpen = $state(false);
	let conflictBusy = $state(false);
	let pending = $state<PendingInsert | null>(null);
	let pickerOpen = $state(false);
	let recoverable = $state<LocalDraft | null>(null);
	let previewToken = $state<string | undefined>(undefined);

	const context = $derived<RenderContext>({
		...baseContext,
		previewToken,
		revision: autosave.revision
	});

	// ----- preview tokens for sandboxed custom HTML (refresh before the 10-minute expiry) -----
	const needsSandbox = $derived(countType(editor.doc, 'custom_html') > 0);
	$effect(() => {
		if (!needsSandbox) return;
		let cancelled = false;
		const refresh = () =>
			apiClient
				.previewToken(homepage.id)
				.then((t) => !cancelled && (previewToken = t.token))
				.catch(() => {});
		void refresh();
		const timer = setInterval(() => void refresh(), 8 * 60 * 1000);
		return () => {
			cancelled = true;
			clearInterval(timer);
		};
	});

	// ----- crash recovery offer -----
	onMount(() => {
		void recovery.get(recoveryKey).then((draft) => {
			if (
				draft &&
				draft.baseRevision >= autosave.revision &&
				JSON.stringify(draft.doc) !== JSON.stringify(editor.doc)
			) {
				recoverable = draft;
			} else if (draft) void recovery.remove(recoveryKey);
		});
		return () => autosave.destroy();
	});

	function restoreLocal() {
		if (!recoverable) return;
		const parsed = homepageConfig.safeParse(recoverable.doc);
		if (parsed.success) {
			editor.replace(parsed.data, true);
			toast.success('Unsaved changes restored');
		}
		recoverable = null;
	}

	// ----- leaving with unsaved changes -----
	const unsaved = () =>
		autosave.dirty || autosave.status === 'saving' || autosave.status === 'retrying';
	beforeNavigate(({ cancel, type, to }) => {
		if (!unsaved()) return;
		if (type === 'leave') {
			cancel(); // the browser shows its own prompt (beforeunload)
			return;
		}
		cancel();
		void autosave.flush().then(() => {
			if (!unsaved() && to) void goto(to.url);
			else if (confirm('Your latest changes have not been saved yet. Leave anyway?') && to) {
				autosave.destroy();
				window.removeEventListener('beforeunload', onBeforeUnload);
				void goto(to.url);
			}
		});
	});
	function onBeforeUnload(e: BeforeUnloadEvent) {
		if (unsaved()) {
			void autosave.flush();
			e.preventDefault();
		}
	}
	function onVisibility() {
		if (document.visibilityState === 'hidden' && autosave.dirty) void autosave.flush();
	}

	// ----- keyboard shortcuts -----
	function isTyping(t: EventTarget | null) {
		const el = t as HTMLElement | null;
		return (
			!!el &&
			(el.isContentEditable ||
				['INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName) ||
				!!el.closest('.monaco-editor'))
		);
	}
	function onKeydown(e: KeyboardEvent) {
		const mod = e.metaKey || e.ctrlKey;
		if (mod && e.key.toLowerCase() === 's') {
			e.preventDefault();
			void autosave.flush();
			return;
		}
		if (isTyping(e.target) || document.querySelector('[role="dialog"], [role="alertdialog"]'))
			return;
		const id = editor.selectedId;
		if (mod && e.key.toLowerCase() === 'z') {
			e.preventDefault();
			if (e.shiftKey) editor.redo();
			else editor.undo();
		} else if (mod && e.key.toLowerCase() === 'y') {
			e.preventDefault();
			editor.redo();
		} else if (mod && e.key.toLowerCase() === 'd' && id) {
			e.preventDefault();
			editor.dispatch({ kind: 'duplicate', id }, { label: 'Duplicate' });
		} else if ((e.key === 'Delete' || e.key === 'Backspace') && id) {
			e.preventDefault();
			const label = editor.describe(id);
			if (editor.dispatch({ kind: 'delete', id }, { label: 'Delete' }))
				editor.announce(
					`Deleted ${label}. Press ${navigator.platform.includes('Mac') ? '⌘' : 'Ctrl'}+Z to undo.`
				);
		} else if (e.key === 'Escape') {
			editor.select(null);
		} else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown') && id) {
			e.preventDefault();
			const info = siblingInfo(editor.doc, id);
			if (!info) return;
			const delta = e.key === 'ArrowUp' ? -1 : 1;
			if (e.shiftKey) moveToAdjacentContainer(id, delta);
			else if (info.index + delta >= 0 && info.index + delta < info.count) {
				editor.dispatch(
					{ kind: 'move', id, toParentId: info.parentId, toIndex: info.index + delta },
					{ label: 'Move' }
				);
				editor.announce(
					`Moved ${editor.describe(id)} to position ${info.index + delta + 1} of ${info.count}`
				);
			}
		}
	}
	function moveToAdjacentContainer(id: string, delta: number) {
		const node = getNode(editor.doc, id);
		const p = parentOf(editor.doc, id);
		if (!node || !p || p.parentId === PAGE) return;
		const containers = editor.doc.sections.filter((s) =>
			node.type === 'shortcut' ? s.type === 'shortcut_group' : s.type === 'content'
		);
		const at = containers.findIndex((s) => s.id === p.parentId);
		const target = containers[at + delta];
		if (
			target &&
			editor.dispatch(
				{ kind: 'move', id, toParentId: target.id, toIndex: delta > 0 ? 0 : Infinity },
				{ label: 'Move' }
			)
		) {
			editor.announce(`Moved ${editor.describe(id)} to ${editor.describe(target.id)}`);
		}
	}

	// ----- images need an asset before they can be inserted -----
	function needsAsset(p: PendingInsert) {
		pending = p;
		pickerOpen = true;
	}

	// ----- publishing -----
	async function publish() {
		publishing = true;
		try {
			await autosave.flush();
			if (autosave.dirty || autosave.status !== 'saved') {
				toast.error('Save your changes before publishing.');
				return;
			}
			homepage = await apiClient.publish(homepage.id, autosave.revision);
			publishedOpen = true;
		} catch (err) {
			if (err instanceof ApiError && err.status === 422) {
				autosave.violations = err.violations;
				toast.error('Fix the highlighted problems before publishing.');
			} else toast.error(err instanceof ApiError ? err.message : 'Publishing failed.');
		} finally {
			publishing = false;
		}
	}
	async function unpublish() {
		try {
			homepage = await apiClient.unpublish(homepage.id);
			toast.success('Homepage unpublished. Its public link no longer works.');
		} catch (err) {
			toast.error(err instanceof ApiError ? err.message : 'Could not unpublish.');
		}
	}
	async function updateMeta(patch: Record<string, unknown>, message: string) {
		try {
			homepage = await apiClient.updateHomepage(homepage.id, patch);
			toast.success(message);
		} catch (err) {
			toast.error(err instanceof ApiError ? err.message : 'Could not update the homepage.');
		}
	}

	async function restoreVersion(versionId: string) {
		await autosave.flush();
		const res = await apiClient.restoreVersion(homepage.id, versionId);
		const parsed = homepageConfig.safeParse(res.configuration);
		if (!parsed.success) throw new Error('invalid');
		editor.replace(parsed.data);
		autosave.resetTo(parsed.data, res.draft_revision);
		homepage = await apiClient.getHomepage(homepage.id);
		toast.success('Version restored to your draft. Publish to make it live.');
	}

	// ----- conflict resolution -----
	async function loadLatest() {
		if (!autosave.conflict) return;
		conflictBusy = true;
		await recovery.put(`${recoveryKey}:backup`, {
			doc: editor.doc,
			baseRevision: autosave.revision,
			savedAt: Date.now()
		});
		const parsed = homepageConfig.safeParse(autosave.conflict.configuration);
		if (parsed.success) {
			const rev = autosave.conflict.revision;
			editor.replace(parsed.data);
			autosave.acceptServer(parsed.data, rev);
			toast.info('Loaded the latest version. Your previous changes were backed up locally.');
		}
		conflictBusy = false;
	}
	async function saveAsCopy() {
		conflictBusy = true;
		try {
			const name = `${editor.doc.metadata.name} (my copy)`.slice(0, 100);
			const created = await homepageApi.create({ name, starter: false });
			await apiClient.saveConfiguration(
				created.id,
				{ ...editor.doc, metadata: { ...editor.doc.metadata, name } },
				created.draft_revision
			);
			const parsed = homepageConfig.safeParse(autosave.conflict?.configuration);
			if (parsed.success && autosave.conflict) {
				const rev = autosave.conflict.revision;
				editor.replace(parsed.data);
				autosave.acceptServer(parsed.data, rev);
			}
			toast.success('Your version was saved as a new homepage.', {
				action: { label: 'Open', onClick: () => goto(`/editor/${created.id}`) }
			});
		} catch (err) {
			toast.error(err instanceof ApiError ? err.message : 'Could not save a copy.');
		} finally {
			conflictBusy = false;
		}
	}
</script>

<svelte:window onkeydown={onKeydown} onbeforeunload={onBeforeUnload} />
<svelte:document onvisibilitychange={onVisibility} />

<div class="flex h-dvh flex-col overflow-hidden">
	<Toolbar
		{editor}
		{autosave}
		{homepage}
		{publishing}
		onpublish={publish}
		onunpublish={unpublish}
		onversions={() => (versionsOpen = true)}
		ontogglelibrary={() => ((showLibrary = !showLibrary), (showInspector = false))}
		ontoggleinspector={() => ((showInspector = !showInspector), (showLibrary = false))}
	/>
	{#if recoverable}
		<div
			class="flex flex-wrap items-center gap-2 border-b bg-warning/15 px-4 py-2 text-sm"
			role="alert"
		>
			<span class="flex-1">
				Unsaved changes from {new Date(recoverable.savedAt).toLocaleString()} were found on this device.
			</span>
			<Button size="sm" onclick={restoreLocal}>Restore them</Button>
			<Button
				size="sm"
				variant="ghost"
				onclick={() => ((recoverable = null), recovery.remove(recoveryKey))}
			>
				Discard
			</Button>
		</div>
	{/if}
	{#if editor.lastError}
		<div class="border-b bg-destructive/10 px-4 py-1.5 text-xs text-destructive" role="alert">
			{editor.lastError}
		</div>
	{/if}
	<div class="relative flex min-h-0 flex-1">
		{#if !editor.previewMode}
			<aside
				class={[
					'w-60 shrink-0 border-r bg-background',
					showLibrary
						? 'absolute inset-y-0 left-0 z-20 shadow-xl lg:static lg:shadow-none'
						: 'hidden lg:block'
				]}
				aria-label="Component library"
			>
				<ComponentLibrary {editor} onNeedsAsset={needsAsset} />
			</aside>
		{/if}
		<section class="min-w-0 flex-1" aria-label="Homepage canvas">
			<Canvas {editor} {context} onNeedsAsset={needsAsset} />
		</section>
		{#if !editor.previewMode}
			<aside
				class={[
					'w-80 shrink-0 border-l bg-background',
					showInspector
						? 'absolute inset-y-0 right-0 z-20 shadow-xl lg:static lg:shadow-none'
						: 'hidden lg:block'
				]}
				aria-label="Properties"
			>
				<Inspector {editor} {violations} />
			</aside>
		{/if}
	</div>
</div>

<div class="sr-only" aria-live="assertive">{editor.announcement}</div>

<PublishDialog
	bind:open={publishedOpen}
	{homepage}
	{user}
	onvisibility={(v) =>
		updateMeta(
			{ visibility: v },
			v === 'public' ? 'Homepage is now public' : 'Anyone with the link can view it'
		)}
	onmakedefault={() => updateMeta({ is_default: true }, `Published at /u/${user.username}`)}
/>
<VersionsDialog
	bind:open={versionsOpen}
	homepageId={homepage.id}
	{context}
	onrestore={restoreVersion}
/>
<ConflictDialog
	open={autosave.status === 'conflict'}
	busy={conflictBusy}
	onload={loadLatest}
	onoverwrite={() => autosave.overwriteServer()}
	onsavecopy={saveAsCopy}
/>
<AssetPicker
	bind:open={pickerOpen}
	title="Choose an image to add"
	onpick={(asset) => {
		if (!pending) return;
		const node = {
			...pending.node,
			properties: { ...pending.node.properties, asset_id: asset.id }
		} as PendingInsert['node'];
		editor.dispatch(
			{ kind: 'insert', node, parentId: pending.parentId, index: pending.index },
			{ label: 'Add image' }
		);
		pending = null;
	}}
	oncancel={() => (pending = null)}
/>
