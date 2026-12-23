import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { validateConfig, validateUrl } from './config.ts';

const FIXTURES = join(import.meta.dirname, '../../../../shared/schemas/fixtures');

describe('shared configuration contract', () => {
	const valid = readdirSync(join(FIXTURES, 'valid')).filter((f) => f.endsWith('.json'));
	it.each(valid)('accepts valid/%s', (file) => {
		const doc = JSON.parse(readFileSync(join(FIXTURES, 'valid', file), 'utf8'));
		const result = validateConfig(doc);
		expect(result.ok ? [] : result.violations).toEqual([]);
	});

	const invalid = readdirSync(join(FIXTURES, 'invalid')).filter(
		(f) => f.endsWith('.json') && !f.endsWith('.expected.json')
	);
	it.each(invalid)('rejects invalid/%s with the expected code and path', (file) => {
		const doc = JSON.parse(readFileSync(join(FIXTURES, 'invalid', file), 'utf8'));
		const expected = JSON.parse(
			readFileSync(join(FIXTURES, 'invalid', file.replace('.json', '.expected.json')), 'utf8')
		);
		const result = validateConfig(doc);
		expect(result.ok).toBe(false);
		if (!result.ok) {
			const match = result.violations.some(
				(v) => v.code === expected.code && v.path.startsWith(expected.path)
			);
			expect(match, JSON.stringify(result.violations)).toBe(true);
		}
	});

	it('has fixtures', () => {
		expect(valid.length).toBeGreaterThanOrEqual(3);
		expect(invalid.length).toBeGreaterThanOrEqual(10);
	});
});

describe('validateUrl', () => {
	it.each([
		'javascript:alert(1)',
		'JaVaScRiPt:alert(1)',
		'data:text/html,x',
		'vbscript:x',
		'file:///etc/passwd',
		'ftp://e.com'
	])('rejects %s', (u) => {
		const r = validateUrl(u);
		expect('code' in r && r.code).toBe('invalid_url_scheme');
	});
	it('normalises', () => {
		expect(validateUrl(' https://GitHub.com ')).toEqual({ url: 'https://github.com/' });
		expect(validateUrl('https://u:p@e.com')).toMatchObject({ code: 'url_credentials_not_allowed' });
		expect(validateUrl('example.com')).toMatchObject({ code: 'invalid_url' });
	});
});
