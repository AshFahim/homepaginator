<script lang="ts">
	import PageHeader from '#lib/components/dashboard/PageHeader.svelte';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import * as Avatar from '#lib/components/ui/avatar/index.ts';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
	import Field from '#lib/components/forms/Field.svelte';
	import { superForm } from 'sveltekit-superforms';
	import { zod4Client } from 'sveltekit-superforms/adapters';
	import { fromAction } from 'svelte/attachments';
	import { deleteAccountSchema, passwordSchema, profileSchema } from '#lib/schemas/forms.ts';
	import { apiClient } from '#lib/api/client.ts';
	import { ApiError } from '#lib/api/errors.ts';
	import { refreshAll } from '$app/navigation';
	import { setMode, userPrefersMode } from 'mode-watcher';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// svelte-ignore state_referenced_locally
	const profile = superForm(data.profile, {
		validators: zod4Client(profileSchema),
		resetForm: false,
		onUpdated: () => refreshAll()
	});
	// svelte-ignore state_referenced_locally
	const password = superForm(data.password, { validators: zod4Client(passwordSchema) });
	// svelte-ignore state_referenced_locally
	const remove = superForm(data.remove, { validators: zod4Client(deleteAccountSchema) });
	const { form: pf, errors: pe, enhance: penh, message: pm, submitting: ps } = profile;
	const { form: wf, errors: we, enhance: wenh, message: wm, submitting: ws } = password;
	const { form: df, errors: de, enhance: denh, submitting: ds } = remove;

	let confirmOpen = $state(false);
	let uploading = $state(false);
	const initials = $derived(
		data.user.display_name
			.split(/\s+/)
			.map((p) => p[0])
			.join('')
			.slice(0, 2)
			.toUpperCase()
	);

	async function setAvatar(assetId: string | null) {
		const fd = new FormData();
		fd.set('asset_id', assetId ?? '');
		const res = await fetch('?/avatar', {
			method: 'POST',
			body: fd,
			headers: { 'x-sveltekit-action': 'true' }
		});
		if (!res.ok) throw new Error('avatar');
		await refreshAll();
	}

	async function onFile(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		uploading = true;
		try {
			const asset = await apiClient.uploadAsset(file);
			await setAvatar(asset.id);
			toast.success('Avatar updated');
		} catch (err) {
			toast.error(err instanceof ApiError ? err.message : 'Upload failed.');
		} finally {
			uploading = false;
			input.value = '';
		}
	}
</script>

<svelte:head><title>Settings · Homepaginator</title></svelte:head>

<PageHeader title="Account settings" description="Profile, security and preferences." />

<div class="max-w-3xl space-y-8 px-5 py-6 sm:px-8">
	<section class="rounded-xl border bg-card" aria-labelledby="profile-h">
		<div class="border-b p-5">
			<h2 id="profile-h" class="font-semibold">Profile</h2>
			<p class="text-sm text-muted-foreground">
				Your username is also your public address: /u/{data.user.username}
			</p>
		</div>
		<div class="flex items-center gap-4 border-b p-5">
			<Avatar.Root class="size-14">
				{#if data.user.avatar_url}<Avatar.Image src={data.user.avatar_url} alt="" />{/if}
				<Avatar.Fallback>{initials}</Avatar.Fallback>
			</Avatar.Root>
			<div class="flex flex-wrap gap-2">
				<label class={buttonVariants({ variant: 'outline', size: 'sm' })}>
					{uploading ? 'Uploading…' : 'Upload avatar'}
					<input
						type="file"
						accept="image/png,image/jpeg,image/webp,image/gif"
						class="sr-only"
						onchange={onFile}
						disabled={uploading}
					/>
				</label>
				{#if data.user.avatar_url}
					<Button
						variant="ghost"
						size="sm"
						onclick={() => setAvatar(null).then(() => toast.success('Avatar removed'))}
					>
						Remove
					</Button>
				{/if}
			</div>
		</div>
		<form
			method="POST"
			action="?/profile"
			class="grid gap-4 p-5 sm:grid-cols-2"
			{@attach fromAction(penh)}
		>
			<Field id="display_name" label="Display name" errors={$pe.display_name}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						name="display_name"
						bind:value={$pf.display_name}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<Field
				id="username"
				label="Username"
				errors={$pe.username}
				hint="Changing it changes your public address."
			>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						name="username"
						bind:value={$pf.username}
						autocapitalize="none"
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<div class="flex items-center gap-3 sm:col-span-2">
				<Button type="submit" disabled={$ps}>{$ps ? 'Saving…' : 'Save profile'}</Button>
				{#if $pm}<p class="text-sm text-success" role="status">{$pm}</p>{/if}
			</div>
		</form>
	</section>

	<section class="rounded-xl border bg-card" aria-labelledby="appearance-h">
		<div class="p-5">
			<h2 id="appearance-h" class="font-semibold">Dashboard appearance</h2>
			<p class="mb-3 text-sm text-muted-foreground">Your homepages keep their own themes.</p>
			<div class="flex gap-2" role="radiogroup" aria-label="Dashboard theme">
				{#each ['light', 'dark', 'system'] as m (m)}
					<Button
						variant={userPrefersMode.current === m ? 'default' : 'outline'}
						size="sm"
						role="radio"
						aria-checked={userPrefersMode.current === m}
						onclick={() => setMode(m as 'light' | 'dark' | 'system')}
					>
						{m[0].toUpperCase() + m.slice(1)}
					</Button>
				{/each}
			</div>
		</div>
	</section>

	<section class="rounded-xl border bg-card" aria-labelledby="security-h">
		<div class="border-b p-5">
			<h2 id="security-h" class="font-semibold">Password</h2>
			<p class="text-sm text-muted-foreground">
				Changing your password signs out your other sessions.
			</p>
		</div>
		<form method="POST" action="?/password" class="grid gap-4 p-5" {@attach fromAction(wenh)}>
			<Field id="current_password" label="Current password" errors={$we.current_password}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						name="current_password"
						type="password"
						autocomplete="current-password"
						bind:value={$wf.current_password}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<div class="grid gap-4 sm:grid-cols-2">
				<Field
					id="new_password"
					label="New password"
					errors={$we.new_password}
					hint="At least 10 characters."
				>
					{#snippet children({ id, invalid, describedBy })}<Input
							{id}
							name="new_password"
							type="password"
							autocomplete="new-password"
							bind:value={$wf.new_password}
							aria-invalid={invalid}
							aria-describedby={describedBy}
						/>{/snippet}
				</Field>
				<Field id="confirm" label="Confirm new password" errors={$we.confirm}>
					{#snippet children({ id, invalid, describedBy })}<Input
							{id}
							name="confirm"
							type="password"
							autocomplete="new-password"
							bind:value={$wf.confirm}
							aria-invalid={invalid}
							aria-describedby={describedBy}
						/>{/snippet}
				</Field>
			</div>
			<div class="flex items-center gap-3">
				<Button type="submit" disabled={$ws}>{$ws ? 'Updating…' : 'Change password'}</Button>
				{#if $wm}<p class="text-sm text-success" role="status">{$wm}</p>{/if}
			</div>
		</form>
	</section>

	<section class="rounded-xl border border-destructive/30" aria-labelledby="danger-h">
		<div class="flex flex-wrap items-center justify-between gap-4 p-5">
			<div>
				<h2 id="danger-h" class="font-semibold text-destructive">Delete account</h2>
				<p class="text-sm text-muted-foreground">Removes your account, homepages and uploads.</p>
			</div>
			<Button variant="destructive" onclick={() => (confirmOpen = true)}>Delete account…</Button>
		</div>
	</section>
</div>

<AlertDialog.Root bind:open={confirmOpen}>
	<AlertDialog.Content>
		<form method="POST" action="?/delete" class="grid gap-4" {@attach fromAction(denh)}>
			<AlertDialog.Header>
				<AlertDialog.Title>Delete your account?</AlertDialog.Title>
				<AlertDialog.Description>
					All homepages, published pages and uploaded images will be removed. This cannot be undone.
				</AlertDialog.Description>
			</AlertDialog.Header>
			<Field id="del-password" label="Password" errors={$de.password}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						name="password"
						type="password"
						autocomplete="current-password"
						bind:value={$df.password}
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<Field id="del-confirm" label="Type DELETE to confirm" errors={$de.confirm}>
				{#snippet children({ id, invalid, describedBy })}<Input
						{id}
						name="confirm"
						bind:value={$df.confirm}
						autocomplete="off"
						aria-invalid={invalid}
						aria-describedby={describedBy}
					/>{/snippet}
			</Field>
			<AlertDialog.Footer>
				<AlertDialog.Cancel type="button">Cancel</AlertDialog.Cancel>
				<Button type="submit" variant="destructive" disabled={$ds}>
					{$ds ? 'Deleting…' : 'Delete account'}
				</Button>
			</AlertDialog.Footer>
		</form>
	</AlertDialog.Content>
</AlertDialog.Root>
