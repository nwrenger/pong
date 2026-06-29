<script lang="ts">
	import api from '$lib/api';
	import {
		VisXYContainer,
		VisLine,
		VisArea,
		VisAxis,
		VisCrosshair,
		VisTooltip,
		VisPlotband
	} from '@unovis/svelte';
	import { Scale } from '@unovis/ts';
	import { onMount } from 'svelte';

	type Range = { label: string; duration: number };
	const presets: Range[] = [
		{ label: '1h', duration: 3600 },
		{ label: '6h', duration: 21600 },
		{ label: '1d', duration: 86400 },
		{ label: '3d', duration: 259200 },
		{ label: '1w', duration: 604800 },
		{ label: '1m', duration: 2_592_000 }
	];

	const MAX_POINTS = 500;
	const THRESHOLD = 1_000;

	let selected = $state(presets[0]);
	let raw: api.Ping[] = $state([]);
	let status: api.Status | undefined = $state();

	function downsample(data: api.Ping[], maxPoints: number): api.Ping[] {
		if (data.length <= maxPoints) return data;
		const bucketSize = Math.ceil(data.length / maxPoints);
		const result: api.Ping[] = [];
		for (let i = 0; i < data.length; i += bucketSize) {
			const bucket = data.slice(i, Math.min(i + bucketSize, data.length));
			const avgPing = bucket.reduce((s, d) => s + d.ping, 0) / bucket.length;
			result.push({
				time: bucket[Math.floor(bucket.length / 2)].time,
				ping: avgPing
			});
		}
		return result;
	}

	function loadPings(range: Range) {
		selected = range;
		const now = Math.floor(Date.now() / 1000);
		const start = now - range.duration;
		const count = Math.ceil(range.duration / 60) + 1;
		api.pings({ start, end: now, count }).then((d) => {
			raw = d;
		});
	}

	function loadStatus() {
		api.status().then((d) => {
			status = d;
		});
	}

	function load() {
		loadPings(selected);
		loadStatus();
	}

	onMount(() => {
		// Initial load
		load();
		// Every 60 seconds, refresh the data
		setInterval(load, 60_000);
	});

	const sampled = $derived(downsample(raw, MAX_POINTS));
	const loss = $derived(
		raw.length === 0
			? 0
			: Math.round((raw.filter((p) => p.ping >= THRESHOLD).length / raw.length) * 100)
	);
	const lossBands = $derived(
		raw.reduce<{ start: number; end: number }[]>((bands, p, i, arr) => {
			if (p.ping >= THRESHOLD) {
				const prev = arr[i - 1];
				if (prev && prev.ping >= THRESHOLD) {
					bands[bands.length - 1].end = p.time;
				} else {
					bands.push({ start: p.time, end: p.time });
				}
			}
			return bands;
		}, [])
	);

	const good = $derived(raw.filter((p) => p.ping != THRESHOLD));
	const stats = $derived(
		good.length === 0
			? { min: 0, avg: 0, max: 0 }
			: {
					min: Math.min(...good.map((d) => d.ping)),
					avg: Math.round((good.reduce((s, d) => s + d.ping, 0) / good.length) * 10) / 10,
					max: Math.max(...good.map((d) => d.ping))
				}
	);

	const x = (d: api.Ping) => d.time * 1000;
	const y = (d: api.Ping) => d.ping;
	const xScale = Scale.scaleTime();

	function formatTime(time: number, selected: Range) {
		const date = new Date(time);
		if (selected.duration <= 86400) {
			return date.toLocaleTimeString(['de'], {
				hour: '2-digit',
				minute: '2-digit'
			});
		} else if (selected.duration <= 259200) {
			return date.toLocaleTimeString(['de'], {
				day: '2-digit',
				month: '2-digit',
				hour: '2-digit',
				minute: '2-digit'
			});
		} else if (selected.duration >= 604800) {
			return date
				.toLocaleTimeString(['de'], {
					day: '2-digit',
					month: '2-digit',
					hour: '2-digit',
					minute: '2-digit'
				})
				.replace(', 00:00', '');
		} else {
			return date.toLocaleTimeString(['de'], {
				day: '2-digit',
				month: '2-digit',
				hour: '2-digit',
				minute: '2-digit'
			});
		}
	}

	function tickFormat(v: number) {
		return formatTime(v, selected);
	}

	function crosshairTemplate(d: api.Ping) {
		if (d.ping >= THRESHOLD) {
			return `<div class="tooltip-line">${formatTime(d.time * 1_000, selected)}</div>
   <div class="tooltip-value !text-error-500">lost</div>`;
		} else {
			return `<div class="tooltip-line">${formatTime(d.time * 1_000, selected)}</div>
   <div class="tooltip-value">${d.ping.toFixed(1)} ms</div>`;
		}
	}

	function fixSafariClipPaths(svg: SVGSVGElement) {
		svg.querySelectorAll<SVGGElement>('[style*="clip-path"]').forEach((element) => {
			element.style.clipPath = 'none';
		});
	}
</script>

<svelte:head>
	<title>Pong</title>
	<meta
		name="description"
		content="Self-hosted network monitoring dashboard for latency, packet loss, and host system metrics."
	/>
	<link rel="canonical" href="http://192.168.177.11/" />
</svelte:head>

<div class="p-4">
	<div class="mx-auto h-full max-w-2xl space-y-6">
		<div class="space-y-4">
			<div class="flex items-center justify-between gap-2">
				<h4 class="h4">Network</h4>
				<div class="flex gap-1 overflow-x-auto" role="group">
					{#each presets as range}
						<button
							class="cursor-pointer rounded-md px-3 py-1 text-sm font-medium transition-all {selected.duration ===
							range.duration
								? 'bg-primary-500 text-primary-50 shadow-sm'
								: 'text-surface-600 hover:bg-surface-300/50 dark:text-surface-400 dark:hover:bg-surface-700/50'}"
							onclick={() => loadPings(range)}
						>
							{range.label}
						</button>
					{/each}
				</div>
			</div>
			<div class="h-99.5 space-y-4">
				{#if sampled.length > 0}
					<div class="card preset-tonal border border-surface-200-800 p-4">
						<div class="chart-stack">
							<VisXYContainer
								data={sampled}
								{xScale}
								height={300}
								duration={0}
								yDomain={[0, 1000]}
								onRenderComplete={fixSafariClipPaths}
								class="chart-layer"
							>
								{#key sampled}
									<VisCrosshair
										{x}
										{y}
										template={crosshairTemplate}
										color="var(--color-primary-400)"
									/>
									<VisTooltip />
								{/key}
								<VisArea {x} {y} color="var(--color-primary-400)" opacity={0.12} />
								<VisLine
									{x}
									{y}
									color="var(--color-primary-500)"
									lineWidth={1.5}
									interpolateMissingData={false}
								/>
								{#each lossBands as band}
									<VisPlotband
										duration={0}
										from={band.start * 1000}
										to={band.end * 1000}
										axis="x"
										color="rgba(244, 63, 94, 0.15)"
									/>
								{/each}
								<VisAxis
									type="x"
									numTicks={6}
									{tickFormat}
									gridLine={false}
									domainLine={false}
									tickTextColor="var(--color-surface-400)"
								/>
								<VisAxis
									type="y"
									gridLine={false}
									domainLine={false}
									tickTextColor="var(--color-surface-400)"
									label="ms"
									labelColor="var(--color-surface-300)"
								/>
							</VisXYContainer>
						</div>
					</div>
					<div
						class="flex flex-nowrap text-nowrap items-center justify-between overflow-x-auto w-full gap-x-6 gap-y-2 card preset-tonal border border-surface-200-800 px-6 py-3 text-sm"
					>
						<div class="flex items-center gap-2">
							<span class="size-2 rounded-full bg-emerald-500"></span>
							<span class="text-surface-500 dark:text-surface-400">Min</span>
							<span class="font-medium text-surface-800 dark:text-surface-100"
								>{stats.min.toFixed(1)} ms</span
							>
						</div>
						<div class="flex items-center gap-2">
							<span class="size-2 rounded-full bg-primary-500"></span>
							<span class="text-surface-500 dark:text-surface-400">Avg</span>
							<span class="font-medium text-surface-800 dark:text-surface-100"
								>{stats.avg.toFixed(1)} ms</span
							>
						</div>
						<div class="flex items-center gap-2">
							<span class="size-2 rounded-full bg-amber-700"></span>
							<span class="text-surface-500 dark:text-surface-400">Max</span>
							<span class="font-medium text-surface-800 dark:text-surface-100"
								>{stats.max.toFixed(1)} ms</span
							>
						</div>
						<div class="flex items-center gap-2">
							<span class="size-2 rounded-full bg-error-500"></span>
							<span class="text-surface-500 dark:text-surface-400">Loss</span>
							<span class="font-medium text-surface-800 dark:text-surface-100">{loss}%</span>
						</div>
					</div>
				{:else}
					<div class="placeholder animate-pulse h-full rounded-xl"></div>
				{/if}
			</div>
		</div>
		<div class="space-y-4">
			<h4 class="h4">System</h4>

			{#if status}
				<div
					class="flex h-12.25 flex-nowrap text-nowrap items-center justify-between overflow-x-auto w-full gap-x-6 gap-y-2 card preset-tonal border border-surface-200-800 px-6 py-3 text-sm"
				>
					<div class="flex items-center gap-2">
						<span class="size-2 rounded-full bg-secondary-500"></span>
						<span class="text-surface-500 dark:text-surface-400">Load</span>
						<span class="font-medium text-surface-800 dark:text-surface-100"
							>{status.load.toFixed(1)}%</span
						>
					</div>
					<div class="flex items-center gap-2">
						<span class="size-2 rounded-full bg-tertiary-500"></span>
						<span class="text-surface-500 dark:text-surface-400">Memory</span>
						<span class="font-medium text-surface-800 dark:text-surface-100"
							>{status.memory_used.toFixed(1)} / {status.memory_total.toFixed(1)} GB</span
						>
					</div>
					<div class="flex items-center gap-2">
						<span class="size-2 rounded-full bg-warning-500"></span>
						<span class="text-surface-500 dark:text-surface-400">Temperature</span>
						<span class="font-medium text-surface-800 dark:text-surface-100"
							>{status.temperature.toFixed(1)} °C</span
						>
					</div>
				</div>
			{:else}
				<div class="placeholder animate-pulse h-12.25 rounded-xl"></div>
			{/if}
		</div>
	</div>
</div>

<style>
	.chart-stack {
		position: relative;
		height: 300px;
		--vis-tooltip-background-color: var(--color-surface-800);
		--vis-tooltip-text-color: var(--color-surface-50);
		--vis-tooltip-border-color: var(--color-surface-600);
		--vis-tooltip-padding: 6px 10px;
		--vis-tooltip-border-radius: 8px;
		--vis-tooltip-box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
		--vis-axis-tick-color: var(--color-surface-200);
	}
	.chart-stack :global(.unovis-xy-container.chart-layer) {
		position: absolute;
		inset: 0;
	}
	.chart-stack :global(.unovis-xy-container.chart-layer + .unovis-xy-container.chart-layer) {
		z-index: 1;
	}
	.chart-stack :global(.tooltip-line) {
		font-size: 0.65rem;
		color: var(--color-surface-400);
	}
	.chart-stack :global(.tooltip-value) {
		font-weight: 700;
		color: var(--color-primary-400);
	}
</style>
