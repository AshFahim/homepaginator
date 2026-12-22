<script lang="ts">
	import { superForm } from 'sveltekit-superforms';
	import { fromAction } from 'svelte/attachments';
	import { zod4Client } from 'sveltekit-superforms/adapters';
	import { loginSchema } from '#lib/schemas/forms.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import Field from '#lib/components/forms/Field.svelte';
	import Loader from '@lucide/svelte/icons/loader-2';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// svelte-ignore state_referenced_locally
	const { form, errors, enhance, submitting, allErrors } = superForm(data.form, {
		validators: zod4Client(loginSchema)
	});
</script>

<svelte:head><title>Sign in · Homepaginator</title></svelte:head>

<h1 class="text-2xl font-semibold tracking-tight">Welcome back</h1>
<p class="mt-1 text-sm text-muted-foreground">Sign in to edit your homepages.</p>

<form method="POST" {@attach fromAction(enhance)} class="mt-8 grid gap-4" novalidate>
	{#if $errors._errors?.length}
		<p class="rounded-md bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert">
			{$errors._errors[0]}
		</p>
	{/if}
	<Field id="email" label="Email" errors={$errors.email}>
		{#snippet children({ id, invalid, describedBy })}
			<Input
				{id}
				name="email"
				type="email"
				autocomplete="email"
				bind:value={$form.email}
				aria-invalid={invalid}
				aria-describedby={describedBy}
			/>
		{/snippet}
	</Field>
	<Field id="password" label="Password" errors={$errors.password}>
		{#snippet children({ id, invalid, describedBy })}
			<Input
				{id}
				name="password"
				type="password"
				autocomplete="current-password"
				bind:value={$form.password}
				aria-invalid={invalid}
				aria-describedby={describedBy}
			/>
		{/snippet}
	</Field>
	<Button type="submit" size="lg" class="mt-2 w-full" disabled={$submitting}>
		{#if $submitting}<Loader class="animate-spin" />{/if}
		Sign in
	</Button>
	<span class="sr-only" aria-live="polite">{$allErrors.length ? 'The form has errors' : ''}</span>
</form>

<p class="mt-6 text-center text-sm text-muted-foreground">
	New here? <a href="/register" class="font-medium text-primary hover:underline">
		Create an account
	</a>
</p>
