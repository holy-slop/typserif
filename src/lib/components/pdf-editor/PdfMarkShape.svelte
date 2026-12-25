<script lang="ts">
	import { arrowHead, NOTE_SIZE, type Mark, type Point } from '#lib/ts/pdf-editor/marks';
	import { BASELINE, LINE_HEIGHT, TEXT_FONT, textLines } from '#lib/ts/pdf-editor/text-metrics';

	let { mark }: { mark: Mark } = $props();

	const UNDERLINE_POSITION = 0.95;
	const STRIKE_POSITION = 0.55;

	const pathThrough = (points: Point[]) => `M${[points[0], ...points].map(({ x, y }) => `${x} ${y}`).join('L')}`;

	function arrowPath(start: Point, end: Point, width: number) {
		const [first, second] = arrowHead(start, end, width);
		return `${pathThrough([start, end])}${pathThrough([first, end, second])}`;
	}
</script>

<g fill="none" stroke-linecap="round" stroke-linejoin="round" pointer-events={mark.kind === 'note' ? 'auto' : undefined}>
	{#if mark.kind === 'highlight'}
		{#each mark.boxes as box}
			<rect x={box.x} y={box.y} width={box.width} height={box.height} fill={mark.color} opacity="0.4" style="mix-blend-mode: multiply;" />
		{/each}
	{:else if mark.kind === 'underline' || mark.kind === 'strikeout'}
		{#each mark.boxes as box}
			{@const y = box.y + box.height * (mark.kind === 'underline' ? UNDERLINE_POSITION : STRIKE_POSITION)}
			<line x1={box.x} x2={box.x + box.width} y1={y} y2={y} stroke={mark.color} />
		{/each}
	{:else if mark.kind === 'pen'}
		<path d={pathThrough(mark.points)} stroke={mark.color} stroke-width={mark.width} />
	{:else if mark.kind === 'rectangle'}
		<rect x={mark.box.x} y={mark.box.y} width={mark.box.width} height={mark.box.height} stroke={mark.color} stroke-width={mark.width} />
	{:else if mark.kind === 'ellipse'}
		<ellipse
			cx={mark.box.x + mark.box.width / 2}
			cy={mark.box.y + mark.box.height / 2}
			rx={mark.box.width / 2}
			ry={mark.box.height / 2}
			stroke={mark.color}
			stroke-width={mark.width}
		/>
	{:else if mark.kind === 'line'}
		<path d={pathThrough([mark.start, mark.end])} stroke={mark.color} stroke-width={mark.width} />
	{:else if mark.kind === 'arrow'}
		<path d={arrowPath(mark.start, mark.end, mark.width)} stroke={mark.color} stroke-width={mark.width} />
	{:else if mark.kind === 'text'}
		<text fill={mark.color} font-size={mark.size} style="font-family: {TEXT_FONT}; white-space: pre;">
			{#each textLines(mark.text) as line, index}<tspan x={mark.box.x} y={mark.box.y + mark.size * (BASELINE + index * LINE_HEIGHT)}>{line}</tspan>{/each}
		</text>
	{:else if mark.kind === 'note'}
		<title>{mark.text}</title>
		<rect x={mark.position.x} y={mark.position.y} width={NOTE_SIZE} height={NOTE_SIZE} fill={mark.color} />
		{#each [0.3, 0.5, 0.7] as share}
			<line x1={mark.position.x + 4} x2={mark.position.x + NOTE_SIZE - 4} y1={mark.position.y + NOTE_SIZE * share} y2={mark.position.y + NOTE_SIZE * share} stroke="#ffffff" stroke-width="1.5" />
		{/each}
	{/if}
</g>
