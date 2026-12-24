<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import { Switch } from '#lib/components/ui/switch/index.ts';
	import { Label } from '#lib/components/ui/label/index.ts';
	import Field from '#lib/components/forms/Field.svelte';
	import { homepageApi } from '#lib/api/client.ts';
	import { ApiError, fieldErrors } from '#lib/api/errors.ts';
	import { createHomepageSchema } from '#lib/schemas/forms.ts';
	import { goto } from '$app/navigation';
	import Plus from '@lucide/svelte/icons/plus';
	import type { ButtonVariant } from '#lib/components/ui/button/index.ts';

	let { variant = 'default', label = 'New homepage' }: { variant?: ButtonVariant; label?: string } =
		$props();
	let open = $state(false);
	let name = $state('My homepage');
	let starter = $state(true);
	let errors = $state<Record<string, string[]>>({});
	let busy = $state(false);

	async function create(e: SubmitEvent) {
		e.preventDefault();
		const parsed = createHomepageSchema.safeParse({ name, starter });
		if (!parsed.success) {
			errors = { name: parsed.error.issues.map((i) => i.message) };
			return;
		}
		busy = true;
		try {
			const h = await homepageApi.create(parsed.data);
			open = false;
			await goto(`/editor/${h.id}`);
		} catch (err) {
			if (err instanceof ApiError)
				errors = err.status === 422 ? fieldErrors(err) : { _form: [err.message] };
			else throw err;
		} finally {
			busy = false;
		}
	}
</script>

<Button {variant} onclick={() => ((open = true), (errors = {}))}><Plus /> {label}</Button>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>Create a homepage</Dialog.Title>
			<Dialog.Description>You can change everything later in the editor.</Dialog.Description>
		</Dialog.Header>
		<form class="grid gap-4" onsubmit={create}>
			{#if errors._form}<p class="text-sm text-destructive" role="alert">{errors._form[0]}</p>{/if}
			<Field id="new-name" label="Name" errors={errors.name}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						bind:value={name}
						maxlength={100}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<div class="flex items-center justify-between gap-4 rounded-lg border p-3">
				<div>
					<Label for="starter">Start with a starter layout</Label>
					<p class="text-xs text-muted-foreground">Clock, search and a few favourite links.</p>
				</div>
				<Switch id="starter" bind:checked={starter} />
			</div>
			<Dialog.Footer>
				<Button variant="outline" type="button" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={busy}>{busy ? 'Creating…' : 'Create and edit'}</Button>
			</Dialog.Footer>
		</form>
		<p class="text-center text-xs text-muted-foreground">
			Or <a class="text-primary hover:underline" href="/templates">start from a template</a>.
		</p>
	</Dialog.Content>
</Dialog.Root>
