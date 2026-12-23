import { describe, expect, it } from 'vitest';
import { backgroundCss, contrastRatio, safeColor, themeVars } from './theme.ts';
import type { Theme } from '#lib/schemas/config.ts';

const base: Theme = {
	mode: 'dark',
	background: { type: 'solid', value: '#101218' },
	accent: '#7c9cff',
	font_family: 'inter',
	radius: 12
};

describe('theme serializer', () => {
	it('emits only known custom properties', () => {
		const vars = themeVars(base);
		expect(Object.keys(vars).every((k) => k.startsWith('--hp-') || k === 'color-scheme')).toBe(
			true
		);
	});
	it('never passes through invalid colors', () => {
		expect(safeColor('red; background:url(https://evil)', '#000000')).toBe('#000000');
		const vars = themeVars({
			...base,
			accent: 'expression(alert(1))',
			background: { type: 'solid', value: 'url(x)' }
		});
		expect(vars['--hp-accent']).toBe('#7c9cff');
		expect(vars['--hp-bg']).toBe('#101218');
	});
	it('clamps radius and falls back for unknown fonts', () => {
		const vars = themeVars({ ...base, radius: 999, font_family: 'Comic Sans' });
		expect(vars['--hp-radius']).toBe('32px');
		expect(vars['--hp-font']).toContain('Inter');
	});
	it('builds gradients from validated stops', () => {
		expect(
			backgroundCss({
				...base,
				background: {
					type: 'gradient',
					angle: 400,
					stops: [
						{ color: '#000', at: 0 },
						{ color: 'bad', at: 150 }
					]
				}
			})
		).toBe('linear-gradient(360deg, #000 0%, #000000 100%)');
	});
	it('computes WCAG contrast', () => {
		expect(contrastRatio('#000000', '#ffffff')).toBeCloseTo(21, 0);
		expect(contrastRatio('#777777', '#888888')).toBeLessThan(4.5);
	});
});
