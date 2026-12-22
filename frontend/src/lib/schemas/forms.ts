/** Form schemas (UX validation). They mirror backend rules; the backend still validates. */
import { z } from 'zod';

export const USERNAME_RE = /^[a-z0-9](?:[a-z0-9-]{1,30}[a-z0-9])$/;
const RESERVED = new Set([
	'about',
	'account',
	'admin',
	'administrator',
	'api',
	'app',
	'apps',
	'asset',
	'assets',
	'auth',
	'blog',
	'dashboard',
	'docs',
	'edit',
	'editor',
	'help',
	'home',
	'homepaginator',
	'login',
	'logout',
	'me',
	'new',
	'null',
	'official',
	'p',
	'preview',
	'privacy',
	'public',
	'register',
	'root',
	'sandbox',
	'security',
	'settings',
	'signin',
	'signup',
	'static',
	'status',
	'support',
	'system',
	'team',
	'templates',
	'terms',
	'u',
	'undefined',
	'user',
	'users',
	'www'
]);

const username = z
	.string()
	.trim()
	.toLowerCase()
	.regex(
		USERNAME_RE,
		'Use 3–32 lowercase letters, numbers or single hyphens (not at the start or end).'
	)
	.refine((u) => !u.includes('--'), 'Avoid double hyphens.')
	.refine((u) => !RESERVED.has(u), 'This username is reserved.');

const password = z
	.string()
	.min(10, 'Use at least 10 characters.')
	.max(128, 'Use at most 128 characters.');

export const loginSchema = z.object({
	email: z.string().trim().email('Enter a valid email address.'),
	password: z.string().min(1, 'Enter your password.').max(512)
});

export const registerSchema = z.object({
	display_name: z
		.string()
		.trim()
		.min(1, 'Enter a display name.')
		.max(80, 'Use at most 80 characters.'),
	username,
	email: z.string().trim().email('Enter a valid email address.'),
	password
});

export const createHomepageSchema = z.object({
	name: z
		.string()
		.trim()
		.min(1, 'Give your homepage a name.')
		.max(100, 'Use at most 100 characters.'),
	description: z.string().trim().max(500, 'Use at most 500 characters.').optional(),
	starter: z.boolean().default(true)
});

export const profileSchema = z.object({
	display_name: z
		.string()
		.trim()
		.min(1, 'Enter a display name.')
		.max(80, 'Use at most 80 characters.'),
	username
});

export const passwordSchema = z
	.object({
		current_password: z.string().min(1, 'Enter your current password.'),
		new_password: password,
		confirm: z.string()
	})
	.refine((v) => v.new_password === v.confirm, {
		message: 'Passwords do not match.',
		path: ['confirm']
	});

export const deleteAccountSchema = z.object({
	password: z.string().min(1, 'Enter your password to confirm.'),
	confirm: z.literal('DELETE', { message: 'Type DELETE to confirm.' })
});
