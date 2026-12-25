<script lang="ts">
	import type { WrittenMark } from '#lib/ts/pdf-editor/marks';
	import type { PageInfo } from '#lib/ts/pdf-editor/pdf-document';
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import { LINE_HEIGHT, TEXT_FONT, textSize } from '#lib/ts/pdf-editor/text-metrics';

	let { session, mark, page, pixelsPerPoint }: { session: PdfSession; mark: WrittenMark; page: PageInfo; pixelsPerPoint: number } = $props();

	const NOTE_WIDTH = 220;
	const NOTE_HEIGHT = 110;

	let position = $derived(mark.kind === 'note' ? mark.position : mark.box);
	let size = $derived(mark.kind === 'text' ? textSize(`${mark.text} `, mark.size) : null);
	let noteLeft = $derived(Math.max(0, Math.min(position.x * pixelsPerPoint, page.width * pixelsPerPoint - NOTE_WIDTH)));
	let noteTop = $derived(Math.max(0, Math.min(position.y * pixelsPerPoint, page.height * pixelsPerPoint - NOTE_HEIGHT)));

	function focusEnd(textarea: HTMLTextAreaElement) {
		textarea.focus({ preventScroll: true });
		textarea.setSelectionRange(textarea.value.length, textarea.value.length);
	}

	function finish() {
		if (session.editing?.id === mark.id) session.finishWriting();
	}
</script>

{#if mark.kind === 'text' && size}
	<textarea
		value={mark.text}
		oninput={(event) => session.writeText(event.currentTarget.value)}
		{@attach focusEnd}
		onblur={finish}
		aria-label="Text on the page"
		spellcheck="false"
		wrap="off"
		class="absolute z-10 m-0 resize-none overflow-hidden border-0 bg-transparent p-0 outline-dashed outline-1 outline-offset-2 outline-blue-500 focus:ring-0"
		style="left: {position.x * pixelsPerPoint}px; top: {position.y * pixelsPerPoint}px; width: {size.width * pixelsPerPoint + 4}px; height: {size.height * pixelsPerPoint}px; color: {mark.color}; font-family: {TEXT_FONT}; font-size: {mark.size * pixelsPerPoint}px; line-height: {LINE_HEIGHT};"
	></textarea>
{:else}
	<textarea
		value={mark.text}
		oninput={(event) => session.writeText(event.currentTarget.value)}
		{@attach focusEnd}
		onblur={finish}
		aria-label="Note"
		placeholder="Write a note"
		class="absolute z-10 resize-none rounded border-2 bg-white p-2 text-sm text-neutral-900 shadow-lg outline-none focus:ring-0"
		style="left: {noteLeft}px; top: {noteTop}px; width: {NOTE_WIDTH}px; height: {NOTE_HEIGHT}px; border-color: {mark.color};"
	></textarea>
{/if}
