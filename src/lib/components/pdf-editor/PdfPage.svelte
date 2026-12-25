<script lang="ts">
	import { markAtPoint, markBounds, moveMark, type Mark, type Point } from '#lib/ts/pdf-editor/marks';
	import { POINTS_TO_PIXELS, renderPdfPage, type PageInfo, type PdfDocument } from '#lib/ts/pdf-editor/pdf-document';
	import { markActions, pageActions, selectionActions, type PdfMenu } from '#lib/ts/pdf-editor/pdf-actions';
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import { selectableText } from '#lib/ts/pdf-editor/text-layer';
	import type { TextRun } from '#lib/ts/pdf-editor/text-runs';
	import { drawnMark, isDrawingTool, isTextMarkup, type DrawingTool } from '#lib/ts/pdf-editor/tools';
	import PdfMarkShape from './PdfMarkShape.svelte';
	import PdfPageNotes from './PdfPageNotes.svelte';
	import PdfWritingBox from './PdfWritingBox.svelte';

	let { session, document, page, pageNumber, scale, showsNotes, onMenu }: { session: PdfSession; document: PdfDocument; page: PageInfo; pageNumber: number; scale: number; showsNotes: boolean; onMenu: (menu: PdfMenu) => void } = $props();

	type Gesture = { kind: 'draw'; tool: DrawingTool; points: Point[] } | { kind: 'move'; mark: Mark; start: Point } | { kind: 'erase'; ids: Set<string> };

	const MOVE_DISTANCE = 1;
	const SELECTION_GAP = 3;

	let surface: HTMLDivElement;
	let gesture: Gesture | null = null;
	let wasWriting = false;
	let runs: TextRun[] = [];
	let draft = $state.raw<Mark | null>(null);
	let erasedIds = $state.raw<string[]>([]);

	let pixelsPerPoint = $derived(scale * POINTS_TO_PIXELS);
	let editing = $derived(session.editing?.page === pageNumber ? session.editing : null);
	let shown = $derived(
		session.history.marks
			.filter((mark) => mark.page === pageNumber && mark.id !== editing?.id && !erasedIds.includes(mark.id))
			.map((mark) => (mark.id === draft?.id ? draft : mark))
	);
	let newDraft = $derived(draft && !session.history.marks.some((mark) => mark.id === draft?.id) ? draft : null);
	let selection = $derived.by(() => {
		const selected = shown.find((mark) => mark.id === session.selectedId);
		return selected ? markBounds(selected) : null;
	});
	let cursor = $derived(!session.canEdit || session.tool === 'select' ? 'default' : session.tool === 'text' ? 'text' : 'crosshair');

	let selectsText = $derived(!session.canEdit || session.tool === 'select');

	async function loadRuns() {
		if (isTextMarkup(session.tool)) runs = await session.runsOn(pageNumber);
	}

	function pointAt(event: MouseEvent): Point {
		const bounds = surface.getBoundingClientRect();
		const clamp = (value: number, limit: number) => Math.max(0, Math.min(limit, value));
		return {
			x: clamp(((event.clientX - bounds.left) / bounds.width) * page.width, page.width),
			y: clamp(((event.clientY - bounds.top) / bounds.height) * page.height, page.height)
		};
	}

	function eraseAt(ids: Set<string>, point: Point) {
		const remaining = session.history.marks.filter((mark) => !ids.has(mark.id));
		const touched = markAtPoint(remaining, pageNumber, point);
		if (!touched) return;
		ids.add(touched.id);
		erasedIds = [...ids];
	}

	function startGesture(event: PointerEvent) {
		wasWriting = session.editing !== null;
		void loadRuns();
		if (event.button !== 0 || !event.isPrimary || !session.canEdit || session.editing) return;
		const point = pointAt(event);
		const { tool } = session;
		if (tool === 'select') {
			const mark = markAtPoint(session.history.marks, pageNumber, point);
			session.selectedId = mark?.id ?? null;
			if (!mark || isTextMarkup(mark.kind)) return;
			gesture = { kind: 'move', mark, start: point };
		} else if (tool === 'eraser') {
			session.selectedId = null;
			const ids = new Set<string>();
			gesture = { kind: 'erase', ids };
			eraseAt(ids, point);
		} else if (isDrawingTool(tool)) {
			session.selectedId = null;
			gesture = { kind: 'draw', tool, points: [point] };
			draft = drawnMark(tool, session.style, pageNumber, [point], runs);
		} else {
			return;
		}
		surface.setPointerCapture(event.pointerId);
	}

	function continueGesture(event: PointerEvent) {
		if (!gesture) return;
		const point = pointAt(event);
		if (gesture.kind === 'move') {
			const by = { x: point.x - gesture.start.x, y: point.y - gesture.start.y };
			if (draft || Math.hypot(by.x, by.y) >= MOVE_DISTANCE) draft = moveMark(gesture.mark, by);
		} else if (gesture.kind === 'erase') {
			eraseAt(gesture.ids, point);
		} else {
			gesture.points.push(...(event.getCoalescedEvents?.() ?? []).map(pointAt), point);
			draft = drawnMark(gesture.tool, session.style, pageNumber, gesture.points, runs);
		}
	}

	function finishGesture() {
		const finished = gesture;
		const mark = draft;
		cancelGesture();
		if (finished?.kind === 'move' && mark) session.replace(mark);
		if (finished?.kind === 'draw' && mark) session.add(mark);
		if (finished?.kind === 'erase') session.remove([...finished.ids]);
	}

	function cancelGesture() {
		gesture = null;
		draft = null;
		erasedIds = [];
	}

	function keepMarkDrag(event: Event) {
		if (gesture) event.preventDefault();
	}

	function openMenu(event: MouseEvent) {
		if ((event as PointerEvent).pointerType === 'touch') return;
		const point = pointAt(event);
		let actions = selectionActions(session);
		if (actions.length === 0 && session.canEdit) {
			const mark = markAtPoint(session.history.marks, pageNumber, point);
			session.selectedId = mark?.id ?? null;
			actions = mark ? markActions(session, mark) : pageActions(session, pageNumber, point);
		}
		if (actions.length === 0) return;
		event.preventDefault();
		onMenu({ x: event.clientX, y: event.clientY, isList: true, actions });
	}

	function write(event: MouseEvent) {
		if (!session.canEdit || session.editing || wasWriting || (session.tool !== 'text' && session.tool !== 'note')) return;
		const point = pointAt(event);
		const existing = markAtPoint(session.history.marks, pageNumber, point);
		if (existing?.kind === session.tool) session.continueWriting(existing);
		else session.startWriting(session.tool, pageNumber, point);
	}

	function openWriting(event: MouseEvent) {
		if (!session.canEdit || session.tool !== 'select') return;
		const mark = markAtPoint(session.history.marks, pageNumber, pointAt(event));
		if (mark?.kind === 'text' || mark?.kind === 'note') session.continueWriting(mark);
	}
</script>

<div data-pdf-page={pageNumber} class="relative shrink-0 bg-white shadow-lg ring-1 ring-black/5" style="width: {page.width * pixelsPerPoint}px; height: {page.height * pixelsPerPoint}px;">
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div
		bind:this={surface}
		class="absolute inset-0"
		style="cursor: {cursor}; touch-action: {session.canEdit && session.tool !== 'select' ? 'none' : 'auto'};"
		onpointerenter={loadRuns}
		onpointerdown={startGesture}
		onpointermove={continueGesture}
		onpointerup={finishGesture}
		onpointercancel={cancelGesture}
		onselectstart={keepMarkDrag}
		ondragstart={(event) => event.preventDefault()}
		onclick={write}
		ondblclick={openWriting}
		oncontextmenu={openMenu}
	>
		<canvas class="block h-full w-full" aria-label="Page {pageNumber}" use:renderPdfPage={{ document, pageNumber, scale }}></canvas>
		<div class="absolute inset-0" use:selectableText={{ document, pageNumber, scale }}></div>
		<svg
			viewBox="0 0 {page.width} {page.height}"
			preserveAspectRatio="none"
			class="absolute inset-0 h-full w-full select-none {selectsText ? 'pointer-events-none' : ''}"
		>
			{#each shown as mark (mark.id)}
				<PdfMarkShape {mark} />
			{/each}
			{#if editing?.kind === 'note'}
				<PdfMarkShape mark={editing} />
			{/if}
			{#if newDraft}
				<PdfMarkShape mark={newDraft} />
			{/if}
			{#if selection}
				<rect
					x={selection.x - SELECTION_GAP}
					y={selection.y - SELECTION_GAP}
					width={selection.width + SELECTION_GAP * 2}
					height={selection.height + SELECTION_GAP * 2}
					fill="none"
					stroke="#2563eb"
					stroke-dasharray="4 3"
				/>
			{/if}
		</svg>
	</div>
	{#if showsNotes}
		<PdfPageNotes {session} {pageNumber} pageHeight={page.height} {pixelsPerPoint} {onMenu} />
	{/if}
	{#if editing && !(showsNotes && editing.kind === 'note')}
		{#key editing.id}
			<PdfWritingBox {session} mark={editing} {page} {pixelsPerPoint} />
		{/key}
	{/if}
</div>
