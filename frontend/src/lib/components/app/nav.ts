import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
import Files from '@lucide/svelte/icons/files';
import LayoutTemplate from '@lucide/svelte/icons/layout-template';
import Settings from '@lucide/svelte/icons/settings';

export const NAV = [
	{ href: '/dashboard', label: 'Overview', icon: LayoutDashboard },
	{ href: '/homepages', label: 'My homepages', icon: Files },
	{ href: '/templates', label: 'Templates', icon: LayoutTemplate },
	{ href: '/settings', label: 'Settings', icon: Settings }
] as const;
