<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import * as Select from '#lib/components/ui/select/index.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import { Textarea } from '#lib/components/ui/textarea/index.ts';
	import Field from '#lib/components/forms/Field.svelte';
	import { apiClient } from '#lib/api/client.ts';
	import { ApiError, fieldErrors } from '#lib/api/errors.ts';
	import type { Homepage, Visibility } from '#lib/types/api.ts';
	import { toast } from 'svelte-sonner';

	interface Props {
		homepage: Homepage;
		open: boolean;
		onsaved: (h: Homepage) => void;
	}
	let { homepage, open = $bindable(), onsaved }: Props = $props();

	let name = $state('');
	let description = $state('');
	let slug = $state('');
	let visibility = $state<Visibility>('private');
	let errors = $state<Record<string, string[]>>({});
	let saving = $state(false);

	$effect(() => {
		if (open) {
			name = homepage.name;
			description = homepage.description ?? '';
			slug = homepage.slug ?? '';
			visibility = homepage.visibility;
			errors = {};
		}
	});

	const VIS = [
		{ value: 'private', label: 'Private', hint: 'Only you can see it.' },
		{
			value: 'unlisted',
			label: 'Unlisted',
			hint: 'Anyone with the link; hidden from search engines.'
		},
		{
			value: 'public',
			label: 'Public',
			hint: 'Anyone can view it and search engines may index it.'
		}
	] as const;

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		errors = {};
		try {
			const updated = await apiClient.updateHomepage(homepage.id, {
				name,
				description: description.trim() || null,
				slug: slug.trim() || null,
				visibility
			});
			toast.success('Homepage settings saved');
			onsaved(updated);
			open = false;
		} catch (err) {
			if (err instanceof ApiError) {
				if (err.code === 'slug_taken') errors = { slug: ['This URL is already taken.'] };
				else if (err.status === 422) errors = fieldErrors(err);
				else errors = { _form: [err.message] };
			} else throw err;
		} finally {
			saving = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>Homepage settings</Dialog.Title>
			<Dialog.Description>Name, address and who can see this homepage.</Dialog.Description>
		</Dialog.Header>
		<form class="grid gap-4" onsubmit={save}>
			{#if errors._form}<p class="text-sm text-destructive" role="alert">{errors._form[0]}</p>{/if}
			<Field id="hp-name" label="Name" errors={errors.name}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						bind:value={name}
						maxlength={100}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<Field
				id="hp-desc"
				label="Description"
				errors={errors.description}
				hint="Used for search engines and link previews."
			>
				{#snippet children({ id, invalid, describedBy })}<Textarea
						{id}
						bind:value={description}
						maxlength={500}
						rows={2}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<Field
				id="hp-slug"
				label="Custom address (optional)"
				errors={errors.slug}
				hint={slug ? `/p/${slug.toLowerCase()}` : 'Also reachable at /p/your-slug.'}
			>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						bind:value={slug}
						placeholder="my-start-page"
						maxlength={64}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<div class="grid gap-1.5">
				<span class="text-sm font-medium" id="vis-label">Visibility</span>
				<Select.Root type="single" bind:value={visibility}>
					<Select.Trigger class="w-full" aria-labelledby="vis-label">
						{VIS.find((v) => v.value === visibility)?.label}
					</Select.Trigger>
					<Select.Content>
						{#each VIS as v (v.value)}<Select.Item value={v.value} label={v.label}>
								{v.label}
							</Select.Item>{/each}
					</Select.Content>
				</Select.Root>
				<p class="text-xs text-muted-foreground">{VIS.find((v) => v.value === visibility)?.hint}</p>
			</div>
			<Dialog.Footer>
				<Button variant="outline" type="button" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={saving}>{saving ? 'Saving…' : 'Save'}</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
