/** Intl-based formatting with graceful fallback for invalid zones/locales. */
export function safeTimeZone(tz: string | undefined): string | undefined {
	if (!tz) return undefined;
	try {
		new Intl.DateTimeFormat('en', { timeZone: tz });
		return tz;
	} catch {
		return undefined;
	}
}

export function safeLocale(locale: string | undefined): string | undefined {
	if (!locale) return undefined;
	try {
		return Intl.getCanonicalLocales(locale)[0];
	} catch {
		return undefined;
	}
}

export function formatClock(
	ms: number,
	opts: { format: '12h' | '24h'; seconds: boolean; timeZone?: string }
): string {
	return new Intl.DateTimeFormat('en-GB', {
		hour: '2-digit',
		minute: '2-digit',
		second: opts.seconds ? '2-digit' : undefined,
		hour12: opts.format === '12h',
		timeZone: safeTimeZone(opts.timeZone)
	}).format(ms);
}

export function formatDate(
	ms: number,
	opts: { format: 'full' | 'long' | 'medium' | 'short'; locale?: string; timeZone?: string }
) {
	return new Intl.DateTimeFormat(safeLocale(opts.locale), {
		dateStyle: opts.format,
		timeZone: safeTimeZone(opts.timeZone)
	}).format(ms);
}
