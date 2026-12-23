<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import type { BeforeNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import { EditorState } from '@codemirror/state';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Editor from '#lib/components/Editor.svelte';
	import MarkdownFormattingBar from '#lib/components/editor/MarkdownFormattingBar.svelte';
	import InsertDialogs from '#lib/components/editor/insert/InsertDialogs.svelte';
	import PlainFileBar from '#lib/components/editor/PlainFileBar.svelte';
	import OutlineSidebar from '#lib/components/editor/OutlineSidebar.svelte';
	import SplitDivider from '#lib/components/editor/SplitDivider.svelte';
	import FileConflictBar from '#lib/components/markdown/FileConflictBar.svelte';
	import MarkdownFileHeader from '#lib/components/markdown/MarkdownFileHeader.svelte';
	import MarkdownPreview from '#lib/components/project/MarkdownPreview.svelte';
	import PromptModal from '#lib/components/PromptModal.svelte';
	import { userStore } from '#lib/ts/account/auth';
	import { useItemWorkspace } from '#lib/ts/account/workspace';
	import { driveImageLibrary, folderOf, loadDriveImages, pathIn, type DriveImage, type DriveImages } from '#lib/ts/drive/drive-images';
	import { fileDataUrl } from '#lib/ts/drive/item-info';
	import { TextFileSession } from '#lib/ts/drive/text-file-session.svelte';
	import { loadTextFile, renameTextFile, textFilePage } from '#lib/ts/drive/text-files';
	import { isMarkdownPath } from '#lib/ts/editor/file-kind';
	import { markdownImageFormat, type ImageLibrary } from '#lib/ts/editor/image-library';
	import { resolveRelativePath } from '#lib/ts/editor/markdown-preview';
	import { revealOffset } from '#lib/ts/editor/preview-sync';
	import { downloadBlob } from '#lib/ts/preview/file-exports';
	import { previewModeStore, splitRatioStore } from '#lib/ts/preview/mode';
	import { editorErrors, editorViewStore, outlineVisibleStore } from '#lib/ts/store';

	const fileId = page.params.id ?? '';

	let session = $state.raw<TextFileSession | null>(null);
	let name = $state('File');
	let role = $state('viewer');
	let problem = $state('');
	let renaming = $state(false);
	let folder = $state('');
	let images = $state.raw<DriveImage[]>([]);
	let imageLibrary = $state.raw<ImageLibrary | null>(null);
	let filePath = $derived(pathIn(folder, name));

	let isMarkdown = $derived(isMarkdownPath(name));
	let canEdit = $derived(role === 'owner' || role === 'editor');
	let showEditor = $derived(!isMarkdown || (canEdit && $previewModeStore !== 'preview'));
	let showPreview = $derived(isMarkdown && (!canEdit || $previewModeStore !== 'editor'));
	let editorExtensions = $derived(canEdit ? [] : [EditorState.readOnly.of(true)]);
	let extension = $derived(name.match(/\.[^.]+$/)?.[0] ?? '');

	async function openFile() {
		try {
			const file = await loadTextFile(fileId);
			name = file.name;
			role = file.effective_role;
			useItemWorkspace(textFilePage(fileId), file, $userStore?.id);
			session = new TextFileSession(fileId, file);
			imageLibrary = driveImageLibrary(fileId, file.folder_id, showImages);
			if (isMarkdown) loadDriveImages(fileId).then(showImages, () => {});
		} catch (error) {
			problem = (error as Error).message;
		}
	}

	function showImages(loaded: DriveImages) {
		folder = folderOf(loaded.file_path);
		images = loaded.images;
	}

	function imageUrl(href: string) {
		const path = resolveRelativePath(filePath, href);
		const image = images.find((candidate) => candidate.path === path);
		return image ? fileDataUrl(image) : null;
	}

	async function rename(newName: string) {
		const fullName = /\.[^.]+$/.test(newName) ? newName : `${newName}${extension}`;
		try {
			await renameTextFile(fileId, fullName);
			name = fullName;
			renaming = false;
		} catch (error) {
			alert((error as Error).message);
		}
	}

	function download() {
		if (session) downloadBlob(new Blob([session.text.toString()], { type: `text/${isMarkdown ? 'markdown' : 'plain'};charset=utf-8` }), name);
	}

	function jumpTo(offset: number) {
		if ($editorViewStore) revealOffset($editorViewStore, offset);
	}

	function saveBeforeLeaving(navigation: BeforeNavigate) {
		if (!session?.hasUnsavedChanges) return;
		const needsAnswer = session.saveState === 'conflict' || session.saveState === 'failed';
		if (navigation.type === 'leave') {
			void session.save();
			navigation.cancel();
		} else if (needsAnswer && !confirm('Your latest changes are not saved. Leave anyway?')) {
			navigation.cancel();
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (!(event.ctrlKey || event.metaKey) || event.altKey || event.key.toLowerCase() !== 's') return;
		event.preventDefault();
		if (canEdit) session?.save();
	}

	beforeNavigate(saveBeforeLeaving);

	onMount(() => {
		editorErrors.set([]);
		openFile();
		return () => {
			if (canEdit) session?.close();
		};
	});
</script>

<svelte:head>
	<title>{name}</title>
</svelte:head>

<svelte:window onkeydown={handleKeydown} />

<div class="flex h-screen flex-col">
	{#if session}
		<MarkdownFileHeader {session} {name} {isMarkdown} {canEdit} canRename={role === 'owner'} onRename={() => (renaming = true)} onDownload={download} />
		{#if session.saveState === 'conflict'}
			<FileConflictBar {session} />
		{/if}
		{#if !isMarkdown}
			<PlainFileBar readOnly={!canEdit} label={extension.slice(1) || 'Text'} />
		{:else if showEditor}
			<MarkdownFormattingBar readOnly={false} />
		{/if}
		<main class="flex min-h-0 flex-1 flex-col border-t border-[var(--color-line)] md:flex-row" style="--editor-grow: {$splitRatioStore}; --preview-grow: {1 - $splitRatioStore};">
			{#if canEdit && isMarkdown && $outlineVisibleStore}
				<OutlineSidebar text={session.text} filePath={name} onJump={jumpTo} />
			{/if}
			{#if showEditor}
				<div class="min-h-0 min-w-0 {showPreview ? 'flex-1 md:flex-[var(--editor-grow)_1_0%]' : 'flex-1'}">
					<Editor ytext={session.text} undoManager={session.undoManager} awarenessProvider={session.editorProvider} filePath={name} extensions={editorExtensions} />
				</div>
			{/if}
			{#if showEditor && showPreview}
				<SplitDivider />
			{/if}
			{#if showPreview}
				<div class="min-h-0 min-w-0 bg-[var(--color-surface)] {showEditor ? 'flex-1 md:flex-[var(--preview-grow)_1_0%]' : 'flex-1'}">
					<MarkdownPreview text={session.text} path={name} resolveImage={imageUrl} />
				</div>
			{/if}
		</main>
	{:else if problem}
		<div class="flex flex-1 flex-col items-center justify-center gap-3 text-center text-[var(--color-ink-muted)]">
			<Icon icon="mdi:file-alert-outline" class="text-4xl" />
			<p class="text-sm">{problem}</p>
			<a href="/drive" class="text-sm font-medium text-[var(--color-accent)] hover:underline">Back to the drive</a>
		</div>
	{:else}
		<div class="flex flex-1 items-center justify-center text-[var(--color-ink-muted)]">
			<Icon icon="mdi:loading" class="animate-spin text-3xl" />
		</div>
	{/if}
</div>

{#if canEdit && isMarkdown && imageLibrary}
	<InsertDialogs {imageLibrary} imageFormat={markdownImageFormat} activePath={filePath} />
{/if}

{#if renaming}
	<PromptModal title="Rename file" label="Name" value={name} confirmLabel="Rename" selectFileName onsubmit={rename} onclose={() => (renaming = false)} />
{/if}
