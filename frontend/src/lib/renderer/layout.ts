import type { Section, SectionLayout } from '#lib/schemas/config.ts';

const clampInt = (n: number | undefined, min: number, max: number, fallback: number) =>
	typeof n === 'number' && Number.isFinite(n)
		? Math.min(max, Math.max(min, Math.round(n)))
		: fallback;

export interface ResolvedGrid {
	cols: number;
	colsTablet: number;
	colsMobile: number;
	gap: number;
	gapTablet: number;
	gapMobile: number;
}

/** Desktop/tablet/mobile column counts. Defaults shrink sensibly when not configured. */
export function resolveGrid(layout: SectionLayout, kind: Section['type']): ResolvedGrid {
	const cols = clampInt(layout.columns, 1, 12, 4);
	const gap = clampInt(layout.gap, 0, 96, 16);
	const t = layout.responsive?.tablet;
	const m = layout.responsive?.mobile;
	const defTablet = kind === 'shortcut_group' ? Math.min(cols, 4) : Math.min(cols, 2);
	const defMobile = kind === 'shortcut_group' ? Math.min(cols, 2) : 1;
	return {
		cols,
		colsTablet: clampInt(t?.columns, 1, 12, defTablet),
		colsMobile: clampInt(m?.columns, 1, 12, defMobile),
		gap,
		gapTablet: clampInt(t?.gap, 0, 96, gap),
		gapMobile: clampInt(m?.gap, 0, 96, Math.min(gap, 12))
	};
}

export function gridVars(g: ResolvedGrid): Record<string, string> {
	return {
		'--cols': String(g.cols),
		'--cols-t': String(g.colsTablet),
		'--cols-m': String(g.colsMobile),
		'--gap': `${g.gap}px`,
		'--gap-t': `${g.gapTablet}px`,
		'--gap-m': `${g.gapMobile}px`
	};
}

export function spanVars(span: number | undefined, g: ResolvedGrid): Record<string, string> {
	const s = clampInt(span, 1, 12, 1);
	return {
		'--span': String(Math.min(s, g.cols)),
		'--span-t': String(Math.min(s, g.colsTablet)),
		'--span-m': String(Math.min(s, g.colsMobile))
	};
}

export function visibilityClasses(
	v: { desktop?: boolean; tablet?: boolean; mobile?: boolean } | undefined
): string {
	if (!v) return '';
	return [
		v.desktop === false && 'hp-hide-d',
		v.tablet === false && 'hp-hide-t',
		v.mobile === false && 'hp-hide-m'
	]
		.filter(Boolean)
		.join(' ');
}
