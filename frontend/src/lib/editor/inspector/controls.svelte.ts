/** Small helpers shared by inspector field components. */
export const inputClass =
	'border-input bg-background focus-visible:border-ring focus-visible:ring-ring/50 h-8 w-full min-w-0 rounded-md border px-2 text-sm outline-none focus-visible:ring-3 aria-invalid:border-destructive';

export const COMMON_TIMEZONES = (() => {
	try {
		return (
			(Intl as unknown as { supportedValuesOf?: (k: string) => string[] }).supportedValuesOf?.(
				'timeZone'
			) ?? []
		);
	} catch {
		return [];
	}
})();

export const CITY_PRESETS = [
	{ name: 'London', latitude: 51.51, longitude: -0.13 },
	{ name: 'New York', latitude: 40.71, longitude: -74.01 },
	{ name: 'San Francisco', latitude: 37.77, longitude: -122.42 },
	{ name: 'Berlin', latitude: 52.52, longitude: 13.41 },
	{ name: 'Paris', latitude: 48.86, longitude: 2.35 },
	{ name: 'Tokyo', latitude: 35.68, longitude: 139.69 },
	{ name: 'Sydney', latitude: -33.87, longitude: 151.21 },
	{ name: 'Dhaka', latitude: 23.81, longitude: 90.41 },
	{ name: 'Mumbai', latitude: 19.08, longitude: 72.88 },
	{ name: 'São Paulo', latitude: -23.55, longitude: -46.63 },
	{ name: 'Toronto', latitude: 43.65, longitude: -79.38 },
	{ name: 'Singapore', latitude: 1.35, longitude: 103.82 }
];
