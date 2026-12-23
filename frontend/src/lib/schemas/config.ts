/**
 * Homepage configuration document, schema version 1 (frontend contract).
 * Mirrors backend/src/schemas/config/{types,validate}.rs and the shared fixtures in
 * shared/schemas/fixtures. The backend is the authority; this exists for instant editor
 * feedback. Change both sides together.
 */
import { z } from 'zod';
export * from './constants.ts';
import {
	COLOR_RE,
	CURRENT_SCHEMA_VERSION,
	FONTS,
	ICONS,
	ID_RE,
	LOCALE_RE,
	MAX_BOOKMARK_ITEMS,
	MAX_COMPONENTS_PER_SECTION,
	MAX_CONFIG_BYTES,
	MAX_CUSTOM_HTML,
	MAX_SEARCH,
	MAX_SECTIONS,
	MAX_TOTAL_COMPONENTS,
	TZ_RE
} from './constants.ts';

// ---------- structural schema (strict: unknown keys rejected) ----------

const color = z.string();
const uuid = z.string().regex(/^[0-9a-f-]{36}$/i, 'Invalid id');
const align = z.enum(['start', 'center', 'end']);

const visibility = z
	.strictObject({
		desktop: z.boolean().default(true),
		tablet: z.boolean().default(true),
		mobile: z.boolean().default(true)
	})
	.optional();

const componentLayout = z
	.strictObject({
		col_span: z.number().int().optional(),
		row_span: z.number().int().optional(),
		align: align.optional()
	})
	.optional();

const typography = z
	.strictObject({
		size: z.number().int().optional(),
		weight: z.number().int().optional(),
		font_family: z.string().optional(),
		color: color.optional()
	})
	.optional();

const icon = z.discriminatedUnion('kind', [
	z.strictObject({ kind: z.literal('lucide'), name: z.string() }),
	z.strictObject({ kind: z.literal('favicon'), asset_id: uuid }),
	z.strictObject({ kind: z.literal('asset'), asset_id: uuid })
]);

export const shortcutProps = z.strictObject({
	title: z.string(),
	url: z.string(),
	icon: icon.optional(),
	description: z.string().optional(),
	open_in_new_tab: z.boolean().default(false),
	background: color.optional(),
	icon_color: color.optional()
});

const base = { id: z.string(), layout: componentLayout, visibility };

export const shortcutComponent = z.strictObject({
	...base,
	type: z.literal('shortcut'),
	properties: shortcutProps
});

export const searchProps = z.strictObject({
	provider: z.enum(['google', 'bing', 'duckduckgo', 'brave']),
	placeholder: z.string().optional(),
	autofocus: z.boolean().default(false)
});
export const clockProps = z.strictObject({
	format: z.enum(['12h', '24h']),
	show_seconds: z.boolean().default(false),
	timezone: z.string().optional(),
	typography,
	align: align.optional()
});
export const dateProps = z.strictObject({
	format: z.enum(['full', 'long', 'medium', 'short']),
	locale: z.string().optional(),
	timezone: z.string().optional(),
	typography,
	align: align.optional()
});
export const weatherProps = z.strictObject({
	location: z.strictObject({ name: z.string(), latitude: z.number(), longitude: z.number() }),
	units: z.enum(['metric', 'imperial']),
	show_forecast: z.boolean().default(false)
});
export const textProps = z.strictObject({
	blocks: z.array(
		z.strictObject({
			kind: z.enum(['heading', 'paragraph']),
			level: z.number().int().optional(),
			text: z.string()
		})
	),
	align: align.optional(),
	typography
});
export const imageProps = z.strictObject({
	asset_id: uuid,
	alt: z.string(),
	decorative: z.boolean().default(false),
	fit: z.enum(['cover', 'contain']),
	radius: z.number().int().default(0),
	max_height: z.number().int().optional(),
	align: align.optional()
});
export const dividerProps = z.strictObject({
	style: z.enum(['solid', 'dashed', 'dotted']),
	thickness: z.number().int()
});
export const spacerProps = z.strictObject({ height: z.number().int() });
export const bookmarkProps = z.strictObject({
	title: z.string().optional(),
	layout: z.enum(['list', 'grid']),
	items: z.array(shortcutComponent)
});
export const customHtmlProps = z.strictObject({
	title: z.string(),
	html: z.string(),
	css: z.string(),
	height: z.number().int()
});

export const component = z.discriminatedUnion('type', [
	shortcutComponent,
	z.strictObject({ ...base, type: z.literal('search'), properties: searchProps }),
	z.strictObject({ ...base, type: z.literal('clock'), properties: clockProps }),
	z.strictObject({ ...base, type: z.literal('date'), properties: dateProps }),
	z.strictObject({ ...base, type: z.literal('weather'), properties: weatherProps }),
	z.strictObject({ ...base, type: z.literal('text'), properties: textProps }),
	z.strictObject({ ...base, type: z.literal('image'), properties: imageProps }),
	z.strictObject({ ...base, type: z.literal('divider'), properties: dividerProps }),
	z.strictObject({ ...base, type: z.literal('spacer'), properties: spacerProps }),
	z.strictObject({ ...base, type: z.literal('bookmark_collection'), properties: bookmarkProps }),
	z.strictObject({ ...base, type: z.literal('custom_html'), properties: customHtmlProps })
]);

const responsiveOverride = z.strictObject({
	columns: z.number().int().optional(),
	gap: z.number().int().optional()
});
export const sectionLayout = z.strictObject({
	type: z.enum(['grid', 'horizontal', 'vertical']),
	columns: z.number().int(),
	gap: z.number().int(),
	responsive: z
		.strictObject({ tablet: responsiveOverride.optional(), mobile: responsiveOverride.optional() })
		.optional()
});
const sectionStyle = z
	.strictObject({
		padding: z.number().int().default(0),
		background: color.optional(),
		radius: z.number().int().default(0),
		border: z.boolean().default(false)
	})
	.optional();
const sectionBase = {
	id: z.string(),
	title: z.string().optional(),
	style: sectionStyle,
	visibility
};

export const section = z.discriminatedUnion('type', [
	z.strictObject({
		...sectionBase,
		type: z.literal('shortcut_group'),
		layout: sectionLayout,
		components: z.array(shortcutComponent)
	}),
	z.strictObject({
		...sectionBase,
		type: z.literal('content'),
		layout: sectionLayout,
		components: z.array(component)
	}),
	z.strictObject({ ...sectionBase, type: z.literal('widget'), component })
]);

const background = z.discriminatedUnion('type', [
	z.strictObject({ type: z.literal('solid'), value: color }),
	z.strictObject({
		type: z.literal('gradient'),
		angle: z.number().int(),
		stops: z.array(z.strictObject({ color, at: z.number().int() }))
	}),
	z.strictObject({
		type: z.literal('image'),
		asset_id: uuid,
		position: z.enum(['center', 'top', 'bottom', 'left', 'right']),
		size: z.enum(['cover', 'contain']),
		blur: z.number().int(),
		overlay: z.strictObject({ color, opacity: z.number() }).optional()
	})
]);

export const theme = z.strictObject({
	mode: z.enum(['light', 'dark', 'system']),
	background,
	accent: color,
	text_color: color.optional(),
	font_family: z.string(),
	radius: z.number().int()
});

export const homepageConfig = z.strictObject({
	schema_version: z.number().int(),
	metadata: z.strictObject({ name: z.string(), description: z.string().optional() }),
	theme,
	layout: z.strictObject({
		type: z.enum(['grid', 'stack']),
		max_width: z.number().int(),
		gap: z.number().int()
	}),
	sections: z.array(section)
});

export type HomepageConfig = z.infer<typeof homepageConfig>;
export type Section = z.infer<typeof section>;
export type Component = z.infer<typeof component>;
export type ComponentType = Component['type'];
export type ShortcutComponent = z.infer<typeof shortcutComponent>;
export type ShortcutProps = z.infer<typeof shortcutProps>;
export type Theme = z.infer<typeof theme>;
export type SectionLayout = z.infer<typeof sectionLayout>;
export type Background = Theme['background'];

// ---------- semantic validation (same codes/paths as the backend) ----------

export interface ConfigViolation {
	path: string;
	code: string;
	message: string;
}

export function validateUrl(raw: string): { url: string } | { code: string; message: string } {
	const trimmed = raw.trim();
	if (!trimmed) return { code: 'required', message: 'A link is required.' };
	if (trimmed.length > 2048)
		return { code: 'too_long', message: 'Links can be at most 2048 characters.' };
	// eslint-disable-next-line no-control-regex
	if (/[\u0000-\u001f\u007f]/.test(trimmed))
		return { code: 'invalid_url', message: 'This is not a valid web address.' };
	let url: URL;
	try {
		url = new URL(trimmed);
	} catch {
		return { code: 'invalid_url', message: 'This is not a valid web address.' };
	}
	if (url.protocol !== 'http:' && url.protocol !== 'https:') {
		return { code: 'invalid_url_scheme', message: 'Only http and https links are allowed.' };
	}
	if (!url.hostname) return { code: 'invalid_url', message: 'This is not a valid web address.' };
	if (url.username || url.password) {
		return {
			code: 'url_credentials_not_allowed',
			message: 'Links must not contain a username or password.'
		};
	}
	return { url: url.href };
}

class Checker {
	out: ConfigViolation[] = [];
	ids = new Set<string>();
	total = 0;
	customHtml = 0;
	search = 0;

	err(path: string, code: string, message: string) {
		this.out.push({ path, code, message });
	}
	text(path: string, value: string | undefined, min: number, max: number) {
		const v = (value ?? '').trim();
		if (v.length < min) this.err(path, 'required', 'This field is required.');
		else if ([...v].length > max) this.err(path, 'too_long', `Must be at most ${max} characters.`);
	}
	range(path: string, value: number | undefined, min: number, max: number) {
		if (value === undefined) return;
		if (value < min || value > max)
			this.err(path, 'out_of_range', `Must be between ${min} and ${max}.`);
	}
	color(path: string, value: string | undefined) {
		if (value !== undefined && !COLOR_RE.test(value))
			this.err(path, 'invalid_color', 'Use a hex color like #7C9CFF.');
	}
	font(path: string, value: string | undefined) {
		if (value !== undefined && !(FONTS as readonly string[]).includes(value)) {
			this.err(path, 'unsupported_font', 'This font is not available.');
		}
	}
	id(path: string, id: string) {
		if (!ID_RE.test(id)) this.err(path, 'invalid_id', 'Invalid component id.');
		else if (this.ids.has(id)) this.err(path, 'duplicate_id', 'Component ids must be unique.');
		else this.ids.add(id);
	}
	typography(path: string, t: z.infer<typeof typography>) {
		if (!t) return;
		this.range(`${path}/size`, t.size, 10, 128);
		if (t.weight !== undefined && ![300, 400, 500, 600, 700].includes(t.weight)) {
			this.err(`${path}/weight`, 'out_of_range', 'Weight must be 300, 400, 500, 600 or 700.');
		}
		this.font(`${path}/font_family`, t.font_family);
		this.color(`${path}/color`, t.color);
	}
	tz(path: string, tz: string | undefined) {
		if (tz !== undefined && (tz.length > 64 || !TZ_RE.test(tz))) {
			this.err(path, 'invalid_timezone', 'Use an IANA time zone such as Europe/Berlin.');
		}
	}
	layout(path: string, l: { col_span?: number; row_span?: number } | undefined) {
		this.range(`${path}/layout/col_span`, l?.col_span, 1, 12);
		this.range(`${path}/layout/row_span`, l?.row_span, 1, 6);
	}
	shortcutProps(p: string, props: ShortcutProps) {
		this.text(`${p}/title`, props.title, 1, 80);
		const u = validateUrl(props.url);
		if ('code' in u) this.err(`${p}/url`, u.code, u.message);
		if (props.description !== undefined) this.text(`${p}/description`, props.description, 0, 200);
		this.color(`${p}/background`, props.background);
		this.color(`${p}/icon_color`, props.icon_color);
		if (props.icon?.kind === 'lucide' && !(ICONS as readonly string[]).includes(props.icon.name)) {
			this.err(`${p}/icon/name`, 'unsupported_icon', 'This icon is not available.');
		}
	}
	shortcut(path: string, c: ShortcutComponent) {
		this.total++;
		this.id(`${path}/id`, c.id);
		this.layout(path, c.layout);
		this.shortcutProps(`${path}/properties`, c.properties);
	}
	component(path: string, c: Component) {
		this.total++;
		this.id(`${path}/id`, c.id);
		this.layout(path, c.layout);
		const p = `${path}/properties`;
		switch (c.type) {
			case 'shortcut':
				return this.shortcutProps(p, c.properties);
			case 'search':
				this.search++;
				if (c.properties.placeholder !== undefined)
					this.text(`${p}/placeholder`, c.properties.placeholder, 0, 80);
				return;
			case 'clock':
				this.tz(`${p}/timezone`, c.properties.timezone);
				return this.typography(`${p}/typography`, c.properties.typography);
			case 'date':
				this.tz(`${p}/timezone`, c.properties.timezone);
				if (c.properties.locale !== undefined && !LOCALE_RE.test(c.properties.locale)) {
					this.err(`${p}/locale`, 'invalid_locale', 'Use a locale such as en-US.');
				}
				return this.typography(`${p}/typography`, c.properties.typography);
			case 'weather': {
				const l = c.properties.location;
				this.text(`${p}/location/name`, l.name, 1, 80);
				if (l.latitude < -90 || l.latitude > 90)
					this.err(
						`${p}/location/latitude`,
						'out_of_range',
						'Latitude must be between -90 and 90.'
					);
				if (l.longitude < -180 || l.longitude > 180)
					this.err(
						`${p}/location/longitude`,
						'out_of_range',
						'Longitude must be between -180 and 180.'
					);
				return;
			}
			case 'text':
				if (c.properties.blocks.length > 50)
					this.err(`${p}/blocks`, 'too_many_items', 'At most 50 text blocks.');
				c.properties.blocks.forEach((b, i) => {
					this.text(`${p}/blocks/${i}/text`, b.text, 0, 2000);
					if (b.kind === 'heading') this.range(`${p}/blocks/${i}/level`, b.level, 1, 3);
				});
				return this.typography(`${p}/typography`, c.properties.typography);
			case 'image':
				this.text(`${p}/alt`, c.properties.alt, 0, 200);
				if (!c.properties.alt.trim() && !c.properties.decorative) {
					this.err(`${p}/alt`, 'required', 'Describe the image, or mark it as decorative.');
				}
				this.range(`${p}/radius`, c.properties.radius, 0, 32);
				this.range(`${p}/max_height`, c.properties.max_height, 40, 1200);
				return;
			case 'divider':
				return this.range(`${p}/thickness`, c.properties.thickness, 1, 4);
			case 'spacer':
				return this.range(`${p}/height`, c.properties.height, 4, 240);
			case 'bookmark_collection':
				if (c.properties.title !== undefined) this.text(`${p}/title`, c.properties.title, 0, 80);
				if (c.properties.items.length > MAX_BOOKMARK_ITEMS) {
					this.err(`${p}/items`, 'too_many_items', `At most ${MAX_BOOKMARK_ITEMS} bookmarks.`);
				}
				c.properties.items.forEach((item, i) => this.shortcut(`${p}/items/${i}`, item));
				return;
			case 'custom_html':
				this.customHtml++;
				this.text(`${p}/title`, c.properties.title, 1, 100);
				this.range(`${p}/height`, c.properties.height, 40, 2000);
				if (new TextEncoder().encode(c.properties.html).length > 64 * 1024)
					this.err(`${p}/html`, 'too_large', 'Custom HTML is limited to 64 KiB.');
				if (new TextEncoder().encode(c.properties.css).length > 64 * 1024)
					this.err(`${p}/css`, 'too_large', 'Custom CSS is limited to 64 KiB.');
				return;
		}
	}
	sectionLayout(path: string, l: SectionLayout) {
		this.range(`${path}/columns`, l.columns, 1, 12);
		this.range(`${path}/gap`, l.gap, 0, 96);
		for (const name of ['tablet', 'mobile'] as const) {
			const o = l.responsive?.[name];
			this.range(`${path}/responsive/${name}/columns`, o?.columns, 1, 12);
			this.range(`${path}/responsive/${name}/gap`, o?.gap, 0, 96);
		}
	}
	section(path: string, s: Section) {
		this.id(`${path}/id`, s.id);
		if (s.title !== undefined) this.text(`${path}/title`, s.title, 0, 100);
		if (s.style) {
			this.range(`${path}/style/padding`, s.style.padding, 0, 96);
			this.range(`${path}/style/radius`, s.style.radius, 0, 32);
			this.color(`${path}/style/background`, s.style.background);
		}
		if (s.type === 'shortcut_group') {
			this.sectionLayout(`${path}/layout`, s.layout);
			s.components.forEach((c, i) => this.shortcut(`${path}/components/${i}`, c));
		} else if (s.type === 'content') {
			this.sectionLayout(`${path}/layout`, s.layout);
			s.components.forEach((c, i) => this.component(`${path}/components/${i}`, c));
		} else {
			if (s.component.type === 'shortcut') {
				this.err(
					`${path}/component/type`,
					'invalid_nesting',
					'Shortcuts belong in a shortcut group.'
				);
			}
			this.component(`${path}/component`, s.component);
		}
	}
	theme(t: Theme) {
		this.color('/theme/accent', t.accent);
		this.color('/theme/text_color', t.text_color);
		this.font('/theme/font_family', t.font_family);
		this.range('/theme/radius', t.radius, 0, 32);
		const bg = t.background;
		if (bg.type === 'solid') this.color('/theme/background/value', bg.value);
		else if (bg.type === 'gradient') {
			this.range('/theme/background/angle', bg.angle, 0, 360);
			if (bg.stops.length < 2 || bg.stops.length > 5)
				this.err('/theme/background/stops', 'out_of_range', 'A gradient needs 2 to 5 colors.');
			bg.stops.forEach((s, i) => {
				this.color(`/theme/background/stops/${i}/color`, s.color);
				this.range(`/theme/background/stops/${i}/at`, s.at, 0, 100);
			});
		} else {
			this.range('/theme/background/blur', bg.blur, 0, 20);
			if (bg.overlay) {
				this.color('/theme/background/overlay/color', bg.overlay.color);
				if (bg.overlay.opacity < 0 || bg.overlay.opacity > 1)
					this.err('/theme/background/overlay/opacity', 'out_of_range', 'Must be between 0 and 1.');
			}
		}
	}
}

function zodPath(path: PropertyKey[]): string {
	return path.length ? '/' + path.map(String).join('/') : '';
}

/** Full validation: structure (Zod) + the same semantic rules as the backend. */
export function validateConfig(
	input: unknown
): { ok: true; config: HomepageConfig } | { ok: false; violations: ConfigViolation[] } {
	if (typeof input !== 'object' || input === null || Array.isArray(input)) {
		return {
			ok: false,
			violations: [
				{ path: '', code: 'invalid_type', message: 'The configuration must be a JSON object.' }
			]
		};
	}
	const version = (input as { schema_version?: unknown }).schema_version;
	if (version !== CURRENT_SCHEMA_VERSION) {
		return {
			ok: false,
			violations: [
				{
					path: '/schema_version',
					code: 'unsupported_schema_version',
					message: 'This configuration version is not supported.'
				}
			]
		};
	}
	const sections = (input as { sections?: unknown }).sections;
	if (Array.isArray(sections)) {
		if (sections.length > MAX_SECTIONS) {
			return {
				ok: false,
				violations: [
					{
						path: '/sections',
						code: 'too_many_sections',
						message: `At most ${MAX_SECTIONS} sections are allowed.`
					}
				]
			};
		}
		for (const [i, s] of sections.entries()) {
			const comps = (s as { components?: unknown })?.components;
			if (Array.isArray(comps) && comps.length > MAX_COMPONENTS_PER_SECTION) {
				return {
					ok: false,
					violations: [
						{
							path: `/sections/${i}/components`,
							code: 'too_many_components',
							message: `A section can hold at most ${MAX_COMPONENTS_PER_SECTION} components.`
						}
					]
				};
			}
		}
	}
	const parsed = homepageConfig.safeParse(input);
	if (!parsed.success) {
		return {
			ok: false,
			violations: parsed.error.issues.map((i) => ({
				path: zodPath(i.path),
				code: 'invalid_structure',
				message: i.message
			}))
		};
	}
	const c = new Checker();
	const cfg = parsed.data;
	c.text('/metadata/name', cfg.metadata.name, 1, 100);
	if (cfg.metadata.description !== undefined)
		c.text('/metadata/description', cfg.metadata.description, 0, 500);
	c.theme(cfg.theme);
	c.range('/layout/max_width', cfg.layout.max_width, 320, 3840);
	c.range('/layout/gap', cfg.layout.gap, 0, 96);
	cfg.sections.forEach((s, i) => c.section(`/sections/${i}`, s));
	if (c.total > MAX_TOTAL_COMPONENTS)
		c.err(
			'/sections',
			'too_many_components',
			`A homepage can hold at most ${MAX_TOTAL_COMPONENTS} components.`
		);
	if (c.customHtml > MAX_CUSTOM_HTML)
		c.err(
			'/sections',
			'too_many_custom_html',
			`At most ${MAX_CUSTOM_HTML} custom HTML blocks are allowed.`
		);
	if (c.search > MAX_SEARCH)
		c.err('/sections', 'too_many_search', `At most ${MAX_SEARCH} search bars are allowed.`);
	// The backend also rejects CSS that loads remote resources; mirror the obvious cases.
	cfg.sections.forEach((s, i) => {
		const comps =
			s.type === 'widget'
				? [[`/sections/${i}/component`, s.component] as const]
				: s.type === 'content'
					? s.components.map((x, j) => [`/sections/${i}/components/${j}`, x] as const)
					: [];
		for (const [p, comp] of comps) {
			if (
				comp.type === 'custom_html' &&
				/@import|expression\s*\(|-moz-binding|behavior\s*:/i.test(comp.properties.css)
			) {
				c.err(`${p}/properties/css`, 'forbidden_css', 'This CSS feature is not allowed.');
			}
		}
	});
	if (new TextEncoder().encode(JSON.stringify(cfg)).length > MAX_CONFIG_BYTES) {
		c.err('', 'too_large', 'The homepage configuration is larger than 256 KiB.');
	}
	return c.out.length ? { ok: false, violations: c.out } : { ok: true, config: cfg };
}
