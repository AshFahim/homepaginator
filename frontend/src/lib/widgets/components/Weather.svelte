<script lang="ts">
	import type { z } from 'zod';
	import type { weatherProps } from '#lib/schemas/config.ts';
	import { useRenderContext } from '../context.ts';
	import { describeWeather, type WeatherIconKey } from '../weather-codes.ts';
	import Sun from '@lucide/svelte/icons/sun';
	import Moon from '@lucide/svelte/icons/moon';
	import CloudSun from '@lucide/svelte/icons/cloud-sun';
	import Cloud from '@lucide/svelte/icons/cloud';
	import CloudFog from '@lucide/svelte/icons/cloud-fog';
	import CloudDrizzle from '@lucide/svelte/icons/cloud-drizzle';
	import CloudRain from '@lucide/svelte/icons/cloud-rain';
	import CloudSnow from '@lucide/svelte/icons/cloud-snow';
	import CloudLightning from '@lucide/svelte/icons/cloud-lightning';
	import type { Component } from 'svelte';

	interface WeatherData {
		temperature: number;
		weather_code: number;
		is_day: boolean;
		daily: {
			date: string;
			weather_code: number;
			temperature_max: number;
			temperature_min: number;
		}[];
	}

	const ICONS: Record<WeatherIconKey, Component> = {
		sun: Sun,
		moon: Moon,
		'cloud-sun': CloudSun,
		cloud: Cloud,
		fog: CloudFog,
		drizzle: CloudDrizzle,
		rain: CloudRain,
		snow: CloudSnow,
		storm: CloudLightning
	};

	interface Props {
		properties: z.infer<typeof weatherProps>;
	}
	let { properties: p }: Props = $props();
	const getCtx = useRenderContext();
	const ctx = $derived(getCtx());
	let data = $state<WeatherData | null>(null);
	let failed = $state(false);

	$effect(() => {
		const { latitude, longitude } = p.location;
		const controller = new AbortController();
		failed = false;
		const url = `${ctx.apiBase}/public/weather?latitude=${encodeURIComponent(latitude)}&longitude=${encodeURIComponent(longitude)}&units=${p.units}`;
		const timeout = setTimeout(() => controller.abort(), 6000);
		fetch(url, { signal: controller.signal })
			.then((r) => (r.ok ? r.json() : Promise.reject(new Error(String(r.status)))))
			.then((d: WeatherData) => (data = d))
			.catch(() => {
				if (!controller.signal.aborted || !data) failed = true;
			})
			.finally(() => clearTimeout(timeout));
		return () => {
			clearTimeout(timeout);
			controller.abort();
		};
	});

	const unit = $derived(p.units === 'imperial' ? '°F' : '°C');
	const current = $derived(data ? describeWeather(data.weather_code, data.is_day) : null);
	const weekday = (d: string) =>
		new Intl.DateTimeFormat(undefined, { weekday: 'short' }).format(new Date(d + 'T12:00:00'));
</script>

<section
	class="hp-weather"
	aria-label="Weather in {p.location.name}"
	aria-busy={!data && !failed}
	data-hp-weather
	data-lat={p.location.latitude}
	data-lon={p.location.longitude}
	data-units={p.units}
	data-name={p.location.name}
	data-forecast={String(p.show_forecast)}
>
	{#if data && current}
		{const Icon = $derived(ICONS[current.icon])}
		<div class="hp-weather-now">
			<Icon size={36} aria-hidden="true" strokeWidth={1.5} />
			<div>
				<p class="hp-weather-temp">{Math.round(data.temperature)}{unit}</p>
				<p class="hp-weather-meta">{current.label} · {p.location.name}</p>
			</div>
		</div>
		{#if p.show_forecast && data.daily.length}
			<ul class="hp-weather-forecast">
				{#each data.daily.slice(1, 4) as day (day.date)}
					{const d = $derived(describeWeather(day.weather_code))}
					{const DayIcon = $derived(ICONS[d.icon])}
					<li>
						<span>{weekday(day.date)}</span>
						<DayIcon size={18} aria-label={d.label} />
						<span>{Math.round(day.temperature_max)}° / {Math.round(day.temperature_min)}°</span>
					</li>
				{/each}
			</ul>
		{/if}
	{:else if failed}
		<p class="hp-weather-meta">Weather for {p.location.name} is unavailable right now.</p>
	{:else}
		<div class="skeleton" aria-hidden="true"></div>
		<span class="sr-only">Loading weather…</span>
	{/if}
</section>

<style>
	.hp-weather {
		min-height: 5.5rem;
		padding: 1rem 1.1rem;
		border-radius: var(--hp-radius);
		background: var(--hp-surface);
		border: 1px solid var(--hp-border);
		color: var(--hp-text);
	}
	/* Global: the public page enhancer builds this markup without Svelte's scoping class. */
	:global(.hp-weather-now) {
		display: flex;
		align-items: center;
		gap: 0.85rem;
		color: var(--hp-accent);
	}
	:global(.hp-weather p) {
		margin: 0;
	}
	:global(.hp-weather-temp) {
		font-size: 1.75rem;
		font-weight: 600;
		color: var(--hp-text);
		line-height: 1.1;
	}
	:global(.hp-weather-meta) {
		font-size: 0.85rem;
		color: var(--hp-muted);
	}
	:global(.hp-weather-forecast) {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.5rem;
		margin: 0.85rem 0 0;
		padding: 0;
		list-style: none;
		font-size: 0.8rem;
		color: var(--hp-muted);
	}
	:global(.hp-weather-forecast li) {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.2rem;
	}
	.skeleton {
		height: 3.5rem;
		border-radius: calc(var(--hp-radius) * 0.6);
		background: var(--hp-surface-hover);
		animation: pulse 1.6s ease-in-out infinite;
	}
	@keyframes pulse {
		50% {
			opacity: 0.5;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.skeleton {
			animation: none;
		}
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
	}
</style>
