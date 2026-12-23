/**
 * Homepage theme → scoped CSS custom properties. Every value is re-validated here before it
 * reaches a style attribute (defence in depth: the backend validated it already). Unknown or
 * invalid values fall back to safe defaults; raw user strings are never emitted.
 */
import { COLOR_RE } from '#lib/schemas/constants.ts';
import type { Theme } from '#lib/schemas/config.ts';
import { fontStack } from './fonts.ts';

const clamp = (n: unknown, min: number, max: number, fallback: number) =>
	typeof n === 'number' && Number.isFinite(n)
		? Math.min(max, Math.max(min, Math.round(n)))
		: fallback;

export const safeColor = (c: unknown, fallback: string): string =>
	typeof c === 'string' && COLOR_RE.test(c) ? c : fallback;

const DEFAULT_TEXT = { light: '#1c1d21', dark: '#e9eaf0' };

/** Picks a readable text color for a hex background (WCAG relative luminance). */
export function luminance(hex: string): number {
	let h = hex.replace('#', '');
	if (h.length === 3 || h.length === 4) h = [...h.slice(0, 3)].map((x) => x + x).join('');
	const rgb = [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
	const lin = rgb.map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
	return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
}

export function contrastRatio(a: string, b: string): number {
	const [l1, l2] = [luminance(a), luminance(b)].sort((x, y) => y - x);
	return (l1 + 0.05) / (l2 + 0.05);
}

/** Representative background color (for contrast checks). */
export function baseBackground(theme: Theme): string {
	const bg = theme.background;
	if (bg.type === 'solid') return safeColor(bg.value, '#101218');
	if (bg.type === 'gradient') return safeColor(bg.stops[0]?.color, '#101218');
	return theme.mode === 'light' ? '#f5f5f5' : '#101218';
}

export function backgroundCss(theme: Theme): string {
	const bg = theme.background;
	if (bg.type === 'solid') return safeColor(bg.value, '#101218');
	if (bg.type === 'gradient') {
		const angle = clamp(bg.angle, 0, 360, 160);
		const stops = bg.stops
			.slice(0, 5)
			.map((s) => `${safeColor(s.color, '#000000')} ${clamp(s.at, 0, 100, 0)}%`)
			.join(', ');
		return bg.stops.length >= 2 ? `linear-gradient(${angle}deg, ${stops})` : '#101218';
	}
	return theme.mode === 'light' ? '#f3f3f1' : '#0e1015';
}

export type ResolvedMode = 'light' | 'dark' | 'system';

/** Returns CSS custom properties for the renderer root. */
export function themeVars(theme: Theme): Record<string, string> {
	const mode: ResolvedMode =
		theme.mode === 'light' || theme.mode === 'dark' ? theme.mode : 'system';
	const base = baseBackground(theme);
	// For solid/gradient backgrounds derive text from the background's luminance when unset.
	const autoText = luminance(base) > 0.4 ? DEFAULT_TEXT.light : DEFAULT_TEXT.dark;
	const text = safeColor(
		theme.text_color,
		mode === 'light' ? DEFAULT_TEXT.light : mode === 'dark' ? DEFAULT_TEXT.dark : autoText
	);
	const darkish = luminance(text) > 0.4;
	return {
		'--hp-bg': backgroundCss(theme),
		'--hp-accent': safeColor(theme.accent, '#7c9cff'),
		'--hp-text': text,
		'--hp-muted': `color-mix(in srgb, ${text} 62%, transparent)`,
		'--hp-surface': darkish ? 'rgb(255 255 255 / 0.065)' : 'rgb(0 0 0 / 0.045)',
		'--hp-surface-hover': darkish ? 'rgb(255 255 255 / 0.11)' : 'rgb(0 0 0 / 0.075)',
		'--hp-border': darkish ? 'rgb(255 255 255 / 0.10)' : 'rgb(0 0 0 / 0.09)',
		'--hp-radius': `${clamp(theme.radius, 0, 32, 12)}px`,
		'--hp-font': fontStack(theme.font_family) ?? fontStack('inter')!,
		'color-scheme': darkish ? 'dark' : 'light'
	};
}

export function styleString(vars: Record<string, string>): string {
	return Object.entries(vars)
		.map(([k, v]) => `${k}: ${v}`)
		.join('; ');
}
