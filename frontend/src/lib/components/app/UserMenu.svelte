<script lang="ts">
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.ts';
	import * as Avatar from '#lib/components/ui/avatar/index.ts';
	import { setMode, userPrefersMode } from 'mode-watcher';
	import Sun from '@lucide/svelte/icons/sun';
	import Moon from '@lucide/svelte/icons/moon';
	import Monitor from '@lucide/svelte/icons/monitor';
	import LogOut from '@lucide/svelte/icons/log-out';
	import Settings from '@lucide/svelte/icons/settings';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import type { User } from '#lib/types/api.ts';

	let { user, compact = false }: { user: User; compact?: boolean } = $props();
	const initials = $derived(
		user.display_name
			.split(/\s+/)
			.map((p) => p[0])
			.join('')
			.slice(0, 2)
			.toUpperCase()
	);
	let logoutForm: HTMLFormElement | undefined = $state();
</script>

<form method="POST" action="/logout" bind:this={logoutForm} class="hidden"></form>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex w-full items-center gap-2.5 rounded-lg p-1.5 text-left outline-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50"
		aria-label="Account menu"
	>
		<Avatar.Root class="size-8">
			{#if user.avatar_url}<Avatar.Image src={user.avatar_url} alt="" />{/if}
			<Avatar.Fallback class="text-xs">{initials}</Avatar.Fallback>
		</Avatar.Root>
		{#if !compact}
			<span class="min-w-0 flex-1">
				<span class="block truncate text-sm font-medium">{user.display_name}</span>
				<span class="block truncate text-xs text-muted-foreground">@{user.username}</span>
			</span>
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content class="w-56" align="end">
		<DropdownMenu.Label class="font-normal">
			<span class="block text-sm font-medium">{user.display_name}</span>
			<span class="block text-xs text-muted-foreground">{user.email}</span>
		</DropdownMenu.Label>
		<DropdownMenu.Separator />
		<DropdownMenu.Item>
			{#snippet child({ props })}<a
					href="/u/{user.username}"
					target="_blank"
					rel="noopener"
					{...props}
				>
					<ExternalLink /> My public page
				</a>{/snippet}
		</DropdownMenu.Item>
		<DropdownMenu.Item>
			{#snippet child({ props })}<a href="/settings" {...props}><Settings /> Settings</a>{/snippet}
		</DropdownMenu.Item>
		<DropdownMenu.Separator />
		<DropdownMenu.Label class="text-xs font-normal text-muted-foreground">Theme</DropdownMenu.Label>
		<DropdownMenu.RadioGroup
			value={userPrefersMode.current}
			onValueChange={(v) => setMode(v as 'light' | 'dark' | 'system')}
		>
			<DropdownMenu.RadioItem value="light"><Sun /> Light</DropdownMenu.RadioItem>
			<DropdownMenu.RadioItem value="dark"><Moon /> Dark</DropdownMenu.RadioItem>
			<DropdownMenu.RadioItem value="system"><Monitor /> System</DropdownMenu.RadioItem>
		</DropdownMenu.RadioGroup>
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => logoutForm?.requestSubmit()}>
			<LogOut /> Sign out
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
