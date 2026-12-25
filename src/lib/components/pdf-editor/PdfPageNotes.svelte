<script lang="ts">
	import type { NoteMark } from '#lib/ts/pdf-editor/marks';
	import { NOTE_CARD_GAP, NOTE_CARD_WIDTH, noteCardTops } from '#lib/ts/pdf-editor/note-layout';
	import { markActions, type PdfMenu } from '#lib/ts/pdf-editor/pdf-actions';
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';

	let { session, pageNumber, pageHeight, pixelsPerPoint, onMenu }: {
		session: PdfSession;
		pageNumber: number;
		pageHeight: number;
		pixelsPerPoint: number;
		onMenu: (menu: PdfMenu) => void;
	} = $props();

	const cardClass = 'absolute rounded border bg-[var(--color-surface)] px-2.5 py-2 text-left text-xs leading-relaxed text-[var(--color-ink)] shadow-sm';

	let heights = $state<Record<string, number>>({});
	let editedNote = $derived(session.editing?.kind === 'note' && session.editing.page === pageNumber ? session.editing : null);
	let notes = $derived.by(() => {
		const saved = session.history.marks.filter((mark): mark is NoteMark => mark.kind === 'note' && mark.page === pageNumber && mark.id !== editedNote?.id);
		return [...saved, ...(editedNote ? [editedNote] : [])].sort((first, second) => first.position.y - second.position.y);
	});
	let tops = $derived(
		noteCardTops(
			notes.map((note) => ({ top: note.position.y * pixelsPerPoint, height: heights[note.id] ?? 0 })),
			pageHeight * pixelsPerPoint
		)
	);

	function focusEnd(textarea: HTMLTextAreaElement) {
		textarea.focus();
		textarea.setSelectionRange(textarea.value.length, textarea.value.length);
	}

	function finish(note: NoteMark) {
		if (session.editing?.id === note.id) session.finishWriting();
	}

	function openNote(note: NoteMark) {
		if (session.canEdit) session.continueWriting(note);
		else session.selectedId = note.id;
	}

	function openMenu(event: MouseEvent, note: NoteMark) {
		if (!session.canEdit) return;
		event.preventDefault();
		session.selectedId = note.id;
		onMenu({ x: event.clientX, y: event.clientY, isList: true, actions: markActions(session, note) });
	}
</script>

<div class="absolute top-0" style="left: calc(100% + {NOTE_CARD_GAP}px); width: {NOTE_CARD_WIDTH}px;">
	{#each notes as note, index (note.id)}
		{@const position = `top: ${tops[index]}px; border-color: ${note.color}; --tw-ring-color: ${note.color};`}
		{#if note.id === editedNote?.id}
			<textarea
				value={note.text}
				oninput={(event) => session.writeText(event.currentTarget.value)}
				{@attach focusEnd}
				bind:offsetHeight={heights[note.id]}
				onblur={() => finish(note)}
				aria-label="Note"
				placeholder="Write a note"
				class="{cardClass} h-28 w-full resize-none outline-none ring-2"
				style={position}
			></textarea>
		{:else}
			<button
				type="button"
				bind:offsetHeight={heights[note.id]}
				onclick={() => openNote(note)}
				oncontextmenu={(event) => openMenu(event, note)}
				class="{cardClass} max-h-60 w-full overflow-y-auto whitespace-pre-wrap break-words hover:bg-[var(--color-surface-sunken)] {session.selectedId === note.id ? 'ring-2' : ''}"
				style={position}
			>{note.text}</button>
		{/if}
	{/each}
</div>
