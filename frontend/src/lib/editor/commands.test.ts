import { describe, expect, it } from 'vitest';
import { apply, CommandError } from './commands.ts';
import { getNode, idsIn, locate, PAGE } from './doc.ts';
import { validateConfig, type HomepageConfig } from '#lib/schemas/config.ts';

function doc(): HomepageConfig {
	return {
		schema_version: 1,
		metadata: { name: 'T' },
		theme: {
			mode: 'dark',
			background: { type: 'solid', value: '#000000' },
			accent: '#ffffff',
			font_family: 'inter',
			radius: 8
		},
		layout: { type: 'stack', max_width: 960, gap: 16 },
		sections: [
			{
				id: 'g1',
				type: 'shortcut_group',
				title: 'A',
				layout: { type: 'grid', columns: 4, gap: 8 },
				components: [
					{
						id: 's1',
						type: 'shortcut',
						properties: { title: 'One', url: 'https://one.example/', open_in_new_tab: false }
					},
					{
						id: 's2',
						type: 'shortcut',
						properties: { title: 'Two', url: 'https://two.example/', open_in_new_tab: false }
					}
				]
			},
			{
				id: 'g2',
				type: 'shortcut_group',
				layout: { type: 'grid', columns: 4, gap: 8 },
				components: []
			},
			{
				id: 'c1',
				type: 'content',
				layout: { type: 'grid', columns: 2, gap: 8 },
				components: [
					{ id: 'clock1', type: 'clock', properties: { format: '24h', show_seconds: false } }
				]
			},
			{
				id: 'w1',
				type: 'widget',
				component: {
					id: 'search1',
					type: 'search',
					properties: { provider: 'google', autofocus: false }
				}
			}
		]
	};
}

const valid = (d: HomepageConfig) => {
	const r = validateConfig(d);
	expect(r.ok ? [] : r.violations).toEqual([]);
};

describe('editor commands', () => {
	it('never mutates the input', () => {
		const d = doc();
		const before = JSON.stringify(d);
		apply(d, { kind: 'delete', id: 's1' });
		apply(d, { kind: 'move', id: 's1', toParentId: 'g2', toIndex: 0 });
		expect(JSON.stringify(d)).toBe(before);
	});

	it('reorders within a group and preserves ids', () => {
		const { doc: d } = apply(doc(), { kind: 'move', id: 's2', toParentId: 'g1', toIndex: 0 });
		const g = d.sections[0];
		expect(g.type === 'shortcut_group' && g.components.map((c) => c.id)).toEqual(['s2', 's1']);
		valid(d);
	});

	it('moves a shortcut between groups', () => {
		const { doc: d, select } = apply(doc(), {
			kind: 'move',
			id: 's1',
			toParentId: 'g2',
			toIndex: 0
		});
		expect(locate(d, 's1')).toEqual({ kind: 'item', sectionIndex: 1, index: 0 });
		expect(select).toBe('s1');
		valid(d);
	});

	it('rejects invalid nesting', () => {
		expect(() =>
			apply(doc(), { kind: 'move', id: 'clock1', toParentId: 'g1', toIndex: 0 })
		).toThrow(CommandError);
		expect(() => apply(doc(), { kind: 'move', id: 'g1', toParentId: 'c1', toIndex: 0 })).toThrow(
			CommandError
		);
		expect(() => apply(doc(), { kind: 'move', id: 'c1', toParentId: 'c1', toIndex: 0 })).toThrow(
			CommandError
		);
	});

	it('wraps components moved to the page and unwraps widgets moved into content', () => {
		const { doc: d1 } = apply(doc(), { kind: 'move', id: 'clock1', toParentId: PAGE, toIndex: 0 });
		expect(d1.sections[0].type).toBe('widget');
		expect(getNode(d1, 'clock1')?.type).toBe('clock');
		valid(d1);
		const { doc: d2 } = apply(doc(), { kind: 'move', id: 'w1', toParentId: 'c1', toIndex: 1 });
		expect(locate(d2, 'search1')).toEqual({ kind: 'item', sectionIndex: 2, index: 1 });
		expect(getNode(d2, 'w1')).toBeNull();
		valid(d2);
		// Moving a widget's component (by id) out of its widget section removes the empty section.
		const { doc: d3 } = apply(doc(), { kind: 'move', id: 'search1', toParentId: 'c1', toIndex: 0 });
		expect(d3.sections.some((s) => s.id === 'w1')).toBe(false);
		valid(d3);
	});

	it('inserts new nodes and enforces limits', () => {
		const shortcut = {
			id: 'new-1',
			type: 'shortcut' as const,
			properties: { title: 'N', url: 'https://n.example/', open_in_new_tab: false }
		};
		const { doc: d } = apply(doc(), { kind: 'insert', node: shortcut, parentId: 'g2', index: 99 });
		expect(locate(d, 'new-1')).toEqual({ kind: 'item', sectionIndex: 1, index: 0 });
		expect(() => apply(d, { kind: 'insert', node: shortcut, parentId: 'g1', index: 0 })).toThrow(
			'Duplicate'
		);
		let many = doc();
		for (let i = 0; i < 2; i++) {
			many = apply(many, {
				kind: 'insert',
				node: {
					id: `srch-${i}`,
					type: 'search',
					properties: { provider: 'bing', autofocus: false }
				},
				parentId: 'c1',
				index: 0
			}).doc;
		}
		expect(() =>
			apply(many, {
				kind: 'insert',
				node: { id: 'srch-x', type: 'search', properties: { provider: 'bing', autofocus: false } },
				parentId: 'c1',
				index: 0
			})
		).toThrow('search');
	});

	it('duplicates with fresh ids', () => {
		const { doc: d, select } = apply(doc(), { kind: 'duplicate', id: 'g1' });
		expect(d.sections).toHaveLength(5);
		const copy = d.sections[1];
		expect(copy.id).not.toBe('g1');
		expect(select).toBe(copy.id);
		const ids = d.sections.flatMap((s) => idsIn(s));
		expect(new Set(ids).size).toBe(ids.length);
		valid(d);
		// Duplicating a widget component duplicates its section.
		const { doc: d2 } = apply(doc(), { kind: 'duplicate', id: 'search1' });
		expect(d2.sections.filter((s) => s.type === 'widget')).toHaveLength(2);
	});

	it('updates props, node fields, theme and page', () => {
		let d = apply(doc(), {
			kind: 'update_props',
			id: 's1',
			patch: { title: 'Renamed', description: undefined }
		}).doc;
		expect(getNode(d, 's1')).toMatchObject({ properties: { title: 'Renamed' } });
		d = apply(d, {
			kind: 'update_node',
			id: 'g1',
			patch: { title: null, layout: { type: 'vertical', columns: 1, gap: 4 } }
		}).doc;
		expect(getNode(d, 'g1')).not.toHaveProperty('title');
		d = apply(d, { kind: 'update_theme', patch: { accent: '#ff0000' } }).doc;
		d = apply(d, {
			kind: 'update_page',
			patch: { metadata: { name: 'New' }, layout: { gap: 40 } }
		}).doc;
		expect(d.theme.accent).toBe('#ff0000');
		expect(d.metadata.name).toBe('New');
		expect(d.layout.gap).toBe(40);
		valid(d);
	});

	it('deletes nodes', () => {
		const { doc: d } = apply(doc(), { kind: 'delete', id: 'g1' });
		expect(getNode(d, 's1')).toBeNull();
		expect(() => apply(d, { kind: 'delete', id: 'g1' })).toThrow(CommandError);
	});

	it('random command sequences always produce valid documents', () => {
		let d = doc();
		const ids = () => d.sections.flatMap((s) => idsIn(s));
		const parents = () => [
			'page',
			...d.sections.filter((s) => s.type !== 'widget').map((s) => s.id)
		];
		let seed = 42;
		const rnd = (n: number) => ((seed = (seed * 1103515245 + 12345) % 2 ** 31), seed % n);
		for (let i = 0; i < 400; i++) {
			const all = ids();
			if (!all.length) break;
			const id = all[rnd(all.length)];
			const op = rnd(3);
			try {
				if (op === 0)
					d = apply(d, {
						kind: 'move',
						id,
						toParentId: parents()[rnd(parents().length)],
						toIndex: rnd(5)
					}).doc;
				else if (op === 1 && all.length < 40) d = apply(d, { kind: 'duplicate', id }).doc;
				else if (op === 2 && all.length > 6) d = apply(d, { kind: 'delete', id }).doc;
			} catch (e) {
				expect(e).toBeInstanceOf(CommandError);
			}
			valid(d);
		}
	});
});
