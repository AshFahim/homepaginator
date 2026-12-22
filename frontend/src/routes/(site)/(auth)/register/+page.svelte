<script lang="ts">
	import { superForm } from 'sveltekit-superforms';
	import { fromAction } from 'svelte/attachments';
	import { zod4Client } from 'sveltekit-superforms/adapters';
	import { registerSchema } from '#lib/schemas/forms.ts';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import Field from '#lib/components/forms/Field.svelte';
	import Loader from '@lucide/svelte/icons/loader-2';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// svelte-ignore state_referenced_locally
	const { form, errors, enhance, submitting } = superForm(data.form, {
		validators: zod4Client(registerSchema)
	});
</script>

<svelte:head><title>Create account · Homepaginator</title></svelte:head>

<h1 class="text-2xl font-semibold tracking-tight">Create your account</h1>
<p class="mt-1 text-sm text-muted-foreground">
	Your public homepage will live at <span class="font-medium text-foreground">
		/u/{$form.username || 'username'}
	</span>.
</p>

<form method="POST" {@attach fromAction(enhance)} class="mt-8 grid gap-4" novalidate>
	{#if $errors._errors?.length}
		<p class="rounded-md bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert">
			{$errors._errors[0]}
		</p>
	{/if}
	<Field id="display_name" label="Display name" errors={$errors.display_name}>
		{#snippet children({ id, invalid, describedBy })}
			<Input
				{id}
				name="display_name"
				autocomplete="name"
				bind:value={$form.display_name}
				aria-invalid={invalid}
				aria-describedby={describedBy}
			/>
		{/snippet}
	</Field>
	<Field
		id="username"
		label="Username"
		errors={$errors.username}
		hint="Lowercase letters, numbers and hyphens."
	>
		{#snippet children({ id, invalid, describedBy })}
			<Input
				{id}
				name="username"
				autocomplete="username"
				autocapitalize="none"
				spellcheck="false"
				bind:value={$form.username}
				aria-invalid={invalid}
				aria-describedby={describedBy}
			/>
		{/snippet}
	</Field>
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
	<Field id="password" label="Password" errors={$errors.password} hint="At least 10 characters.">
		{#snippet children({ id, invalid, describedBy })}
			<Input
				{id}
				name="password"
				type="password"
				autocomplete="new-password"
				bind:value={$form.password}
				aria-invalid={invalid}
				aria-describedby={describedBy}
			/>
		{/snippet}
	</Field>
	<Button type="submit" size="lg" class="mt-2 w-full" disabled={$submitting}>
		{#if $submitting}<Loader class="animate-spin" />{/if}
		Create account
	</Button>
</form>

<p class="mt-6 text-center text-sm text-muted-foreground">
	Already have an account? <a href="/login" class="font-medium text-primary hover:underline">
		Sign in
	</a>
</p>
