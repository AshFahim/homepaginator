import type { FontId } from '#lib/schemas/constants.ts';

/** CSS font stacks for allowlisted fonts. Font files are self-hosted (fontsource); the
 * browser downloads only the faces a page actually uses. */
export const FONT_STACKS: Record<FontId, string> = {
	system: "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif",
	inter: "'Inter Variable', ui-sans-serif, system-ui, sans-serif",
	'space-grotesk': "'Space Grotesk Variable', ui-sans-serif, system-ui, sans-serif",
	lora: "'Lora Variable', ui-serif, Georgia, serif",
	'jetbrains-mono': "'JetBrains Mono Variable', ui-monospace, 'SFMono-Regular', monospace",
	serif: "ui-serif, Georgia, 'Times New Roman', serif",
	mono: "ui-monospace, 'SFMono-Regular', Menlo, monospace"
};

export const FONT_LABELS: Record<FontId, string> = {
	system: 'System',
	inter: 'Inter',
	'space-grotesk': 'Space Grotesk',
	lora: 'Lora',
	'jetbrains-mono': 'JetBrains Mono',
	serif: 'Serif',
	mono: 'Monospace'
};

export function fontStack(id: string | undefined): string | undefined {
	if (!id) return undefined;
	return (FONT_STACKS as Record<string, string>)[id];
}
