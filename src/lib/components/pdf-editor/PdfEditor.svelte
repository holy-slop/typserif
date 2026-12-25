<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { Snippet } from 'svelte';
	import { POINTS_TO_PIXELS } from '#lib/ts/pdf-editor/pdf-document';
	import { NOTES_SPACE } from '#lib/ts/pdf-editor/note-layout';
	import { selectionActions, type PdfMenu } from '#lib/ts/pdf-editor/pdf-actions';
	import { exportedFile, type ExportedFile, type PdfExportKind } from '#lib/ts/pdf-editor/share-file';
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import PdfActionMenu from './PdfActionMenu.svelte';
	import PdfNotices from './PdfNotices.svelte';
	import PdfPage from './PdfPage.svelte';
	import PdfToolbar from './PdfToolbar.svelte';

	let { session, name, wantsToEdit, before, actions, onExport }: {
		session: PdfSession;
		name: string;
		wantsToEdit: boolean;
		before?: Snippet;
		actions?: Snippet;
		onExport: (file: ExportedFile) => void | Promise<void>;
	} = $props();

	const PAGE_MARGIN = 24;
	const MIN_WIDTH_FOR_NOTES = 720;
	const MAX_FIT_SCALE = 1.5;
	const MIN_SCALE = 0.25;
	const MAX_SCALE = 4;
	const MENU_OFFSET = 14;
	const EXPORT_MENU_GAP = 4;
	const saveLabels = { saved: 'Saved', unsaved: 'Not saved yet', saving: 'Saving', failed: 'Could not save', conflict: 'Not saved' };

	let viewportWidth = $state(0);
	let chosenScale = $state<number | null>(null);
	let exportProblem = $state('');
	let menu = $state.raw<PdfMenu | null>(null);

	let widestPage = $derived(session.pages.reduce((widest, page) => Math.max(widest, page.width), 1) * POINTS_TO_PIXELS);
	let hasNotes = $derived(session.editing?.kind === 'note' || session.history.marks.some((mark) => mark.kind === 'note'));
	let showsNotes = $derived(hasNotes && viewportWidth >= MIN_WIDTH_FOR_NOTES);
	let fitWidth = $derived(viewportWidth - PAGE_MARGIN - (showsNotes ? NOTES_SPACE : PAGE_MARGIN));
	let fitScale = $derived(fitWidth > 0 ? Math.min(MAX_FIT_SCALE, fitWidth / widestPage) : 1);
	let scale = $derived(chosenScale ?? fitScale);
	let hasRoomBeside = $derived((viewportWidth - widestPage * scale) / 2 >= NOTES_SPACE);
	let rightMargin = $derived(showsNotes && !hasRoomBeside ? NOTES_SPACE : PAGE_MARGIN);

	const barButton = 'rounded p-1 text-lg text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]';

	function zoomBy(change: number) {
		chosenScale = Math.max(MIN_SCALE, Math.min(MAX_SCALE, Math.round((scale + change) * 4) / 4));
	}

	async function exportAs(kind: PdfExportKind) {
		exportProblem = '';
		try {
			await onExport(exportedFile(kind, name, await session.editedPdf()));
		} catch (error) {
			exportProblem = error instanceof Error ? error.message : String(error);
		}
	}

	function openExportMenu(event: MouseEvent) {
		const button = (event.currentTarget as HTMLElement).getBoundingClientRect();
		menu = {
			x: button.left,
			y: button.bottom + EXPORT_MENU_GAP,
			isList: true,
			actions: [
				{ label: 'PDF with annotations (.pdf)', icon: 'mdi:file-pdf-box', run: () => void exportAs('pdf') },
				{ label: 'Typserif file (.tys)', icon: 'mdi:share-variant-outline', run: () => void exportAs('tys') }
			]
		};
	}

	function isTyping(target: EventTarget | null) {
		return target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));
	}

	function shortcutFor(event: KeyboardEvent): (() => void) | null {
		const key = event.key.toLowerCase();
		const command = (event.ctrlKey || event.metaKey) && !event.altKey;
		if (command && key === 's') return () => void session.save();
		if (key === 'escape' && session.editing) return () => session.finishWriting();
		if (isTyping(event.target)) return null;
		if (command && key === 'z') return () => (event.shiftKey ? session.redo() : session.undo());
		if (command && key === 'y') return () => session.redo();
		if ((key === 'delete' || key === 'backspace') && session.selectedId) return () => session.selectedId && session.remove([session.selectedId]);
		if (key === 'escape' && session.selectedId) return () => (session.selectedId = null);
		if (key === 'escape' && session.tool !== 'select') return () => session.useTool('select');
		return null;
	}

	const isInMenu = (event: Event) => event.target instanceof Element && event.target.closest('[data-pdf-menu]') !== null;

	function hideMenu(event: PointerEvent) {
		if (!isInMenu(event)) menu = null;
	}

	function offerSelectionActions(event: PointerEvent) {
		if (event.button !== 0 || !session.canEdit || session.tool !== 'select' || session.editing || isInMenu(event)) return;
		if (event.target instanceof Element && event.target.closest('[role="toolbar"]')) return;
		setTimeout(() => {
			const actions = selectionActions(session);
			if (actions.length === 0) return;
			session.selectedId = null;
			menu = { x: event.clientX, y: event.clientY + MENU_OFFSET, isList: false, actions };
		});
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && menu) {
			menu = null;
			event.preventDefault();
			event.stopPropagation();
			return;
		}
		if (!session.canEdit) return;
		const run = shortcutFor(event);
		if (!run) return;
		event.preventDefault();
		event.stopPropagation();
		run();
	}

	function keepArrowKeys(event: KeyboardEvent) {
		if (isTyping(event.target)) event.stopPropagation();
	}
</script>

<svelte:window onkeydowncapture={handleKeydown} onpointerdowncapture={hideMenu} onpointerup={offerSelectionActions} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="flex h-full min-h-0 w-full flex-col bg-[var(--color-surface-muted)]" onkeydown={keepArrowKeys}>
	<div class="flex items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-1.5 text-sm text-[var(--color-ink)]">
		{@render before?.()}
		<Icon icon="mdi:file-pdf-box" class="shrink-0 text-lg text-[var(--color-accent)]" />
		<span class="min-w-0 truncate font-medium" title={name}>{name}</span>
		{#if session.pages.length > 0}
			<span class="shrink-0 text-xs text-[var(--color-ink-muted)]">{session.pages.length} {session.pages.length === 1 ? 'page' : 'pages'}</span>
		{/if}
		{#if session.canEdit && !session.loading}
			<span role="status" title={session.saveProblem || undefined} class="shrink-0 text-xs text-[var(--color-ink-muted)]">{saveLabels[session.saveState]}</span>
		{:else if !wantsToEdit}
			<span class="shrink-0 text-xs text-[var(--color-ink-muted)]">View only</span>
		{/if}
		<div class="flex-1"></div>
		<button type="button" title="Zoom out" aria-label="Zoom out" onclick={() => zoomBy(-0.25)} class={barButton}><Icon icon="mdi:minus" /></button>
		<button type="button" title="Fit the width" onclick={() => (chosenScale = null)} class="min-w-11 rounded px-1 text-xs tabular-nums text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">{Math.round(scale * 100)}%</button>
		<button type="button" title="Zoom in" aria-label="Zoom in" onclick={() => zoomBy(0.25)} class={barButton}><Icon icon="mdi:plus" /></button>
		{#if session.document}
			<button type="button" title="Export" aria-label="Export" aria-haspopup="menu" onclick={openExportMenu} class={barButton}><Icon icon="mdi:download" /></button>
		{/if}
		{@render actions?.()}
	</div>

	{#if session.canEdit && session.document}
		<PdfToolbar {session} />
	{/if}
	<PdfNotices {session} {wantsToEdit} />
	{#if exportProblem}
		<p role="alert" class="border-b border-[var(--color-line)] px-3 py-1.5 text-xs text-[var(--color-danger)]">{exportProblem}</p>
	{/if}

	<div class="min-h-0 flex-1 overflow-auto" onscroll={() => (menu = null)} bind:clientWidth={viewportWidth}>
		{#if session.document}
			{@const document = session.document}
			{#key document}
				<div class="flex w-max min-w-full flex-col items-center gap-6" style="padding: {PAGE_MARGIN}px {rightMargin}px {PAGE_MARGIN}px {PAGE_MARGIN}px;">
					{#each session.pages as page, index (index)}
						<PdfPage {session} {document} {page} pageNumber={index + 1} {scale} {showsNotes} onMenu={(opened) => (menu = opened)} />
					{/each}
				</div>
			{/key}
		{:else}
			<div class="flex h-full flex-col items-center justify-center gap-3 text-[var(--color-ink-muted)]">
				<Icon icon={session.loadProblem ? 'mdi:alert-circle-outline' : 'mdi:loading'} class="text-3xl {session.loadProblem ? '' : 'animate-spin'}" />
				{#if session.loadProblem}<p class="text-sm">{session.loadProblem}</p>{/if}
			</div>
		{/if}
	</div>
</div>

{#if menu}
	<PdfActionMenu {menu} onClose={() => (menu = null)} />
{/if}
