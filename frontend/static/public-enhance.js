/*
 * Homepaginator public page enhancer (~2 KB). Public homepages render on the server without
 * hydrating any framework code; this script keeps clocks/dates ticking and loads weather.
 * DOM is built with textContent/createElementNS only (no innerHTML).
 */
(function () {
	'use strict';
	var ICONS = {"sun":[["circle",{"cx":"12","cy":"12","r":"4"}],["path",{"d":"M12 2v2"}],["path",{"d":"M12 20v2"}],["path",{"d":"m4.93 4.93 1.41 1.41"}],["path",{"d":"m17.66 17.66 1.41 1.41"}],["path",{"d":"M2 12h2"}],["path",{"d":"M20 12h2"}],["path",{"d":"m6.34 17.66-1.41 1.41"}],["path",{"d":"m19.07 4.93-1.41 1.41"}]],"moon":[["path",{"d":"M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401"}]],"cloud-sun":[["path",{"d":"M12 2v2"}],["path",{"d":"m4.93 4.93 1.41 1.41"}],["path",{"d":"M20 12h2"}],["path",{"d":"m19.07 4.93-1.41 1.41"}],["path",{"d":"M15.947 12.65a4 4 0 0 0-5.925-4.128"}],["path",{"d":"M13 22H7a5 5 0 1 1 4.9-6H13a3 3 0 0 1 0 6"}]],"cloud":[["path",{"d":"M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9"}]],"fog":[["path",{"d":"M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"}],["path",{"d":"M16 17H7"}],["path",{"d":"M17 21H9"}]],"drizzle":[["path",{"d":"M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"}],["path",{"d":"M8 19v1"}],["path",{"d":"M8 14v1"}],["path",{"d":"M16 19v1"}],["path",{"d":"M16 14v1"}],["path",{"d":"M12 21v1"}],["path",{"d":"M12 16v1"}]],"rain":[["path",{"d":"M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"}],["path",{"d":"M16 14v6"}],["path",{"d":"M8 14v6"}],["path",{"d":"M12 16v6"}]],"snow":[["path",{"d":"M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"}],["path",{"d":"M8 15h.01"}],["path",{"d":"M8 19h.01"}],["path",{"d":"M12 17h.01"}],["path",{"d":"M12 21h.01"}],["path",{"d":"M16 15h.01"}],["path",{"d":"M16 19h.01"}]],"storm":[["path",{"d":"M6 16.326A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 .5 8.973"}],["path",{"d":"m13 12-3 5h4l-3 5"}]]};
	var SVG = 'http://www.w3.org/2000/svg';
	function icon(key, size) {
		var svg = document.createElementNS(SVG, 'svg');
		var attrs = { width: size, height: size, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': '1.5', 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' };
		for (var a in attrs) svg.setAttribute(a, attrs[a]);
		(ICONS[key] || ICONS.cloud).forEach(function (n) {
			var el = document.createElementNS(SVG, n[0]);
			for (var k in n[1]) el.setAttribute(k, n[1][k]);
			svg.appendChild(el);
		});
		return svg;
	}
	function tz(v) {
		if (!v) return undefined;
		try { new Intl.DateTimeFormat('en', { timeZone: v }); return v; } catch { return undefined; }
	}
	function locale(v) {
		if (!v) return undefined;
		try { return Intl.getCanonicalLocales(v)[0]; } catch { return undefined; }
	}
	function tickClock(el) {
		var d = el.dataset, time = el.querySelector('time');
		if (!time) return;
		var fmt = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', second: d.seconds === 'true' ? '2-digit' : undefined, hour12: d.format === '12h', timeZone: tz(d.tz) });
		function run() { var now = new Date(); time.textContent = fmt.format(now); time.setAttribute('datetime', now.toISOString()); }
		run();
		setInterval(run, d.seconds === 'true' ? 1000 : 5000);
	}
	function tickDate(el) {
		var d = el.dataset, time = el.querySelector('time');
		if (!time) return;
		var fmt = new Intl.DateTimeFormat(locale(d.locale), { dateStyle: d.format || 'full', timeZone: tz(d.tz) });
		function run() { time.textContent = fmt.format(new Date()); }
		run();
		setInterval(run, 60000);
	}
	function describe(code, day) {
		if (code === 0) return ['Clear', day ? 'sun' : 'moon'];
		if (code <= 2) return ['Partly cloudy', 'cloud-sun'];
		if (code === 3) return ['Overcast', 'cloud'];
		if (code === 45 || code === 48) return ['Fog', 'fog'];
		if (code >= 51 && code <= 57) return ['Drizzle', 'drizzle'];
		if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return ['Rain', 'rain'];
		if ((code >= 71 && code <= 77) || code === 85 || code === 86) return ['Snow', 'snow'];
		if (code >= 95) return ['Thunderstorm', 'storm'];
		return ['Unknown', 'cloud'];
	}
	function h(tag, cls, text) {
		var el = document.createElement(tag);
		if (cls) el.className = cls;
		if (text != null) el.textContent = text;
		return el;
	}
	function loadWeather(el) {
		var d = el.dataset;
		var unit = d.units === 'imperial' ? '\u00b0F' : '\u00b0C';
		var url = '/api/public/weather?latitude=' + encodeURIComponent(d.lat) + '&longitude=' + encodeURIComponent(d.lon) + '&units=' + encodeURIComponent(d.units);
		var ctrl = window.AbortController ? new AbortController() : null;
		var timer = setTimeout(function () { if (ctrl) ctrl.abort(); }, 6000);
		fetch(url, ctrl ? { signal: ctrl.signal } : {})
			.then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
			.then(function (w) {
				var cur = describe(w.weather_code, w.is_day);
				var body = h('div', 'hp-weather-now');
				body.appendChild(icon(cur[1], 36));
				var text = h('div');
				text.appendChild(h('p', 'hp-weather-temp', Math.round(w.temperature) + unit));
				text.appendChild(h('p', 'hp-weather-meta', cur[0] + ' \u00b7 ' + d.name));
				body.appendChild(text);
				var nodes = [body];
				if (d.forecast === 'true' && w.daily && w.daily.length > 1) {
					var ul = h('ul', 'hp-weather-forecast');
					var wd = new Intl.DateTimeFormat(undefined, { weekday: 'short' });
					w.daily.slice(1, 4).forEach(function (day) {
						var li = h('li');
						var dd = describe(day.weather_code, true);
						li.appendChild(h('span', null, wd.format(new Date(day.date + 'T12:00:00'))));
						var ic = icon(dd[1], 18);
						ic.setAttribute('aria-label', dd[0]);
						ic.removeAttribute('aria-hidden');
						li.appendChild(ic);
						li.appendChild(h('span', null, Math.round(day.temperature_max) + '\u00b0 / ' + Math.round(day.temperature_min) + '\u00b0'));
						ul.appendChild(li);
					});
					nodes.push(ul);
				}
				el.replaceChildren.apply(el, nodes);
				el.removeAttribute('aria-busy');
			})
			.catch(function () {
				el.replaceChildren(h('p', 'hp-weather-meta', 'Weather for ' + d.name + ' is unavailable right now.'));
				el.removeAttribute('aria-busy');
			})
			.finally(function () { clearTimeout(timer); });
	}
	function init() {
		document.querySelectorAll('[data-hp-clock]').forEach(tickClock);
		document.querySelectorAll('[data-hp-date]').forEach(tickDate);
		document.querySelectorAll('[data-hp-weather]').forEach(loadWeather);
	}
	if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
	else init();
})();
