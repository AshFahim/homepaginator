<script lang="ts">
	import './layout.css';
	import '@fontsource-variable/inter';
	import { ModeWatcher } from 'mode-watcher';
	import { Toaster } from '#lib/components/ui/sonner/index.ts';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<ModeWatcher disableHeadScriptInjection />
<Toaster richColors position="bottom-right" />
{@render children()}
