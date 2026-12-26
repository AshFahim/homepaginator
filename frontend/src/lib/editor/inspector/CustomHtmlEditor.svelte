<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import * as Tabs from '#lib/components/ui/tabs/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { mode } from 'mode-watcher';
	import { loadMonaco, type Monaco } from './monaco.ts';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';

	interface Props {
		open: boolean;
		html: string;
		css: string;
		onapply: (v: { html: string; css: string }) => void;
	}
	let { open = $bindable(), html, css, onapply }: Props = $props();

	let tab = $state<'html' | 'css'>('html');
	let host: HTMLDivElement | undefined = $state();
	let loading = $state(true);
	let failed = $state(false);
	let draftHtml = $state('');
	let draftCss = $state('');
	const LIMIT = 64 * 1024;
	const size = (s: string) => new TextEncoder().encode(s).length;
	const tooBig = $derived(size(draftHtml) > LIMIT || size(draftCss) > LIMIT);

	$effect(() => {
		if (!open || !host) return;
		draftHtml = html;
		draftCss = css;
		let disposed = false;
		let editor: import('monaco-editor').editor.IStandaloneCodeEditor | null = null;
		const models: import('monaco-editor').editor.ITextModel[] = [];
		loading = true;
		failed = false;
		loadMonaco()
			.then((monaco: Monaco) => {
				if (disposed || !host) return;
				const htmlModel = monaco.editor.createModel(draftHtml, 'html');
				const cssModel = monaco.editor.createModel(draftCss, 'css');
				models.push(htmlModel, cssModel);
				htmlModel.onDidChangeContent(() => (draftHtml = htmlModel.getValue()));
				cssModel.onDidChangeContent(() => (draftCss = cssModel.getValue()));
				editor = monaco.editor.create(host, {
					model: tab === 'html' ? htmlModel : cssModel,
					theme: mode.current === 'dark' ? 'vs-dark' : 'vs',
					automaticLayout: true,
					minimap: { enabled: false },
					fontSize: 13,
					tabSize: 2,
					wordWrap: 'on',
					scrollBeyondLastLine: false
				});
				loading = false;
				switchModel = (t) => editor?.setModel(t === 'html' ? htmlModel : cssModel);
			})
			.catch(() => {
				failed = true;
				loading = false;
			});
		return () => {
			disposed = true;
			editor?.dispose();
			models.forEach((m) => m.dispose());
			switchModel = () => {};
		};
	});

	let switchModel: (t: 'html' | 'css') => void = () => {};
	$effect(() => switchModel(tab));
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="flex h-[85vh] flex-col sm:max-w-4xl">
		<Dialog.Header>
			<Dialog.Title>Custom HTML & CSS</Dialog.Title>
			<Dialog.Description class="flex items-start gap-1.5">
				<ShieldCheck class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
				Runs in an isolated sandbox: no JavaScript, forms or external resources. Scripts, event handlers
				and remote URLs are removed when saved.
			</Dialog.Description>
		</Dialog.Header>
		<Tabs.Root bind:value={tab}>
			<Tabs.List>
				<Tabs.Trigger value="html">HTML</Tabs.Trigger>
				<Tabs.Trigger value="css">CSS</Tabs.Trigger>
			</Tabs.List>
		</Tabs.Root>
		<div class="relative min-h-0 flex-1 overflow-hidden rounded-md border">
			<div
				bind:this={host}
				class="absolute inset-0"
				aria-label="{tab.toUpperCase()} code editor"
			></div>
			{#if loading}<p
					class="absolute inset-0 grid place-items-center text-sm text-muted-foreground"
				>
					Loading editor…
				</p>{/if}
			{#if failed}
				<div class="absolute inset-0 grid gap-2 p-3">
					<label class="text-sm font-medium" for="fallback-code">{tab.toUpperCase()}</label>
					{#if tab === 'html'}
						<textarea
							id="fallback-code"
							class="min-h-0 flex-1 rounded-md border bg-background p-2 font-mono text-xs"
							bind:value={draftHtml}></textarea>
					{:else}
						<textarea
							id="fallback-code"
							class="min-h-0 flex-1 rounded-md border bg-background p-2 font-mono text-xs"
							bind:value={draftCss}></textarea>
					{/if}
				</div>
			{/if}
		</div>
		<Dialog.Footer class="items-center">
			<p class={['mr-auto text-xs', tooBig ? 'text-destructive' : 'text-muted-foreground']}>
				HTML {(size(draftHtml) / 1024).toFixed(1)} KiB · CSS {(size(draftCss) / 1024).toFixed(1)} KiB
				· limit 64 KiB each
			</p>
			<Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
			<Button
				disabled={tooBig}
				onclick={() => (onapply({ html: draftHtml, css: draftCss }), (open = false))}
			>
				Apply
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
