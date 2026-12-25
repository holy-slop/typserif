<script lang="ts">
	import { insetCorners, zoomColors, zoomFromDrag, type ZoomArea } from '#lib/ts/editor/figures/figure-grid';

	let { zoom = $bindable(), preview }: { zoom: ZoomArea; preview: string | null } = $props();

	let picture = $state<HTMLElement | null>(null);
	let dragStart: { x: number; y: number } | null = null;

	function pointIn(event: PointerEvent) {
		const box = picture?.getBoundingClientRect();
		return box ? { x: event.clientX - box.left, y: event.clientY - box.top } : null;
	}

	function startDrag(event: PointerEvent) {
		dragStart = pointIn(event);
		picture?.setPointerCapture(event.pointerId);
	}

	function drag(event: PointerEvent) {
		const point = pointIn(event);
		if (!dragStart || !point || !picture) return;
		zoom = { ...zoom, ...zoomFromDrag(dragStart, point, { width: picture.clientWidth, height: picture.clientHeight }) };
	}

	const numbers: { key: 'x' | 'y' | 'size' | 'inset'; label: string; smallest: number }[] = [
		{ key: 'x', label: 'Left %', smallest: 0 },
		{ key: 'y', label: 'Top %', smallest: 0 },
		{ key: 'size', label: 'Area %', smallest: 2 },
		{ key: 'inset', label: 'Inset %', smallest: 10 },
	];

	function setNumber(key: 'x' | 'y' | 'size' | 'inset', value: number, smallest: number) {
		if (Number.isFinite(value)) zoom = { ...zoom, [key]: Math.min(100, Math.max(smallest, Math.round(value))) };
	}
</script>

<div class="flex flex-wrap gap-4 rounded-md border border-[var(--color-line)] p-3">
	{#if preview}
		<div
			bind:this={picture}
			role="presentation"
			class="relative w-56 shrink-0 cursor-crosshair touch-none select-none self-start"
			onpointerdown={startDrag}
			onpointermove={drag}
			onpointerup={() => (dragStart = null)}
			onpointercancel={() => (dragStart = null)}
		>
			<img src={preview} alt="" draggable="false" class="block w-full" />
			<span class="pointer-events-none absolute aspect-square border-2" style="left: {zoom.x}%; top: {zoom.y}%; width: {zoom.size}%; border-color: {zoom.color}"></span>
		</div>
	{/if}
	<div class="grid min-w-48 flex-1 grid-cols-2 content-start gap-2 text-xs text-[var(--color-ink-muted)]">
		<p class="col-span-2">Drag on the image to choose the area. Every image in the grid uses the same one.</p>
		{#each numbers as { key, label, smallest } (key)}
			<label class="flex flex-col gap-0.5">
				{label}
				<input type="number" min={smallest} max="100" value={zoom[key]} oninput={(event) => setNumber(key, event.currentTarget.valueAsNumber, smallest)} class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
			</label>
		{/each}
		<label class="flex flex-col gap-0.5">
			Inset corner
			<select bind:value={zoom.corner} class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none">
				{#each insetCorners as corner (corner)}<option value={corner}>{corner}</option>{/each}
			</select>
		</label>
		<label class="flex flex-col gap-0.5">
			Frame color
			<select bind:value={zoom.color} class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none">
				{#each zoomColors as color (color)}<option value={color}>{color}</option>{/each}
			</select>
		</label>
	</div>
</div>
