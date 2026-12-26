<script lang="ts">
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';

	interface Props {
		open: boolean;
		busy: boolean;
		onload: () => void;
		onoverwrite: () => void;
		onsavecopy: () => void;
	}
	let { open, busy, onload, onoverwrite, onsavecopy }: Props = $props();
</script>

<AlertDialog.Root {open}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>This homepage was changed somewhere else</AlertDialog.Title>
			<AlertDialog.Description>
				Another tab or device saved a newer draft. Autosave is paused so nothing is lost. Choose how
				to continue:
			</AlertDialog.Description>
		</AlertDialog.Header>
		<div class="grid gap-2">
			<Button
				variant="outline"
				class="h-auto justify-start py-2 text-left whitespace-normal"
				disabled={busy}
				onclick={onload}
			>
				<span>
					<strong class="block">Load the latest version</strong><span
						class="text-xs text-muted-foreground"
					>
						Your changes here are kept as a local backup.
					</span>
				</span>
			</Button>
			<Button
				variant="outline"
				class="h-auto justify-start py-2 text-left whitespace-normal"
				disabled={busy}
				onclick={onoverwrite}
			>
				<span>
					<strong class="block">Keep my version</strong><span class="text-xs text-muted-foreground">
						Replace the other draft with what you see here.
					</span>
				</span>
			</Button>
			<Button
				variant="outline"
				class="h-auto justify-start py-2 text-left whitespace-normal"
				disabled={busy}
				onclick={onsavecopy}
			>
				<span>
					<strong class="block">Save mine as a new homepage</strong><span
						class="text-xs text-muted-foreground"
					>
						Both versions are kept.
					</span>
				</span>
			</Button>
		</div>
	</AlertDialog.Content>
</AlertDialog.Root>
