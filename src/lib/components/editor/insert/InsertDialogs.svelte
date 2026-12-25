<script lang="ts">
    import { editorViewStore } from '#lib/ts/store';
    import { insertDialogStore } from '#lib/ts/editor/insert-dialog';
    import { insertAtCursor, insertBlock, relativePathTo } from '#lib/ts/editor/insert';
    import { symbolCategories, type PickerCharacter } from '#lib/ts/editor/symbols';
    import { emojiCategories } from '#lib/ts/editor/emoji';
    import { drawingReference, latexImageFormat, type ImageCodeFormat, type ImageLibrary } from '#lib/ts/editor/image-library';
    import { buildTableCode, emptyGrid, findTableAt, type FoundTable, type TableGrid } from '#lib/ts/editor/table-grid';
    import type { DataFileStore } from '#lib/ts/data-table/linked-copies';
    import DataTableModal from '#lib/components/data-table/DataTableModal.svelte';
    import TableEditorModal from './TableEditorModal.svelte';
    import PromptModal from '#lib/components/PromptModal.svelte';
    import { imageFileName } from '#lib/ts/drawing/image-copies';
    import { attachImagePaste } from '#lib/ts/editor/image-paste';
    import FigureGridModal from './FigureGridModal.svelte';
    import NotationModal from './NotationModal.svelte';
    import { openFiles } from '#lib/ts/collab/yjs-project';
    import { gridImageSource } from '#lib/ts/editor/figures/grid-images';
    import InsertImageModal from './InsertImageModal.svelte';
    import InsertTableModal from './InsertTableModal.svelte';
    import InsertDocumentModal from './InsertDocumentModal.svelte';
    import CharacterPickerModal from './CharacterPickerModal.svelte';

    let { docId = undefined, projectId = undefined, imageLibrary, imageFormat, dataFiles = undefined, activePath = '' }: {
        docId?: string;
        projectId?: string;
        imageLibrary: ImageLibrary;
        imageFormat: ImageCodeFormat;
        dataFiles?: DataFileStore;
        activePath?: string;
    } = $props();

    let resolvedImageFormat: ImageCodeFormat = $derived(activePath
        ? { ...imageFormat, build: (path: string, width: string) => imageFormat.build(relativePathTo(activePath, path), width) }
        : imageFormat
    );

    $effect(() => {
        const view = $editorViewStore;
        if (!view) return;
        return attachImagePaste(view, imageLibrary, resolvedImageFormat);
    });

    function close() {
        insertDialogStore.set(null);
    }

    function insertInline(insertion: string) {
        if ($editorViewStore) insertAtCursor($editorViewStore, insertion);
    }

    function insertAsBlock(block: string, importLine?: string) {
        if ($editorViewStore) insertBlock($editorViewStore, block, importLine);
        close();
    }

    function pickCharacter(entry: PickerCharacter) {
        insertInline(entry.character);
    }

    let tableSyntax = $derived<'typst' | 'latex'>(imageFormat === latexImageFormat ? 'latex' : 'typst');

    async function mathTexts() {
        const extension = tableSyntax === 'latex' ? /\.tex$/i : /\.typ$/i;
        const projectTexts = openFiles().filter((file) => extension.test(file.path)).map((file) => file.text.toString());
        return projectTexts.length > 0 ? projectTexts : [$editorViewStore?.state.doc.toString() ?? ''];
    }

    let foundTable = $state<FoundTable | null>(null);
    let tableGrid = $state<TableGrid | null>(null);

    $effect(() => {
        if ($insertDialogStore !== 'table-editor') {
            tableGrid = null;
            return;
        }
        const view = $editorViewStore;
        foundTable = view ? findTableAt(view.state, view.state.selection.main.head, tableSyntax) : null;
        tableGrid = foundTable?.grid ?? emptyGrid(tableSyntax);
    });

    async function createDrawing(title: string) {
        const name = title.trim();
        if (!name) return;
        const response = await fetch('/api/docs', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            // The server puts the drawing where this document or project finds it: beside it when someone else owns it.
            body: JSON.stringify({ title: name, language: 'drawing', for_document_id: docId, for_project_id: projectId })
        });
        if (!response.ok) {
            alert((await response.text()) || 'The drawing could not be made');
            return;
        }
        const drawing: { id: string; title?: string } = await response.json();
        const drawingTitle = drawing.title ?? name;
        window.open(`/drawing/${drawing.id}`, '_blank', 'noopener');
        if (imageFormat.buildDrawing) {
            const owner = docId ? `document_id=${encodeURIComponent(docId)}` : projectId ? `project_id=${encodeURIComponent(projectId)}` : null;
            const reference = (owner && (await drawingReference(owner, drawing.id))) || drawingTitle;
            insertAsBlock(imageFormat.buildDrawing(reference, imageFormat.defaultWidth), imageFormat.drawingImport);
            return;
        }
        insertAsBlock(imageFormat.build(imageFileName(drawingTitle, 'png'), imageFormat.defaultWidth));
    }

    function saveTable(grid: TableGrid) {
        const view = $editorViewStore;
        const code = buildTableCode(grid, foundTable);
        if (view && foundTable && foundTable.to <= view.state.doc.length) {
            view.dispatch({ changes: { from: foundTable.from, to: foundTable.to, insert: code }, userEvent: 'input' });
            view.focus();
            close();
            return;
        }
        insertAsBlock(grid.syntax === 'typst' ? `#${code}` : code);
    }
</script>

{#if $insertDialogStore === 'image'}
    <InsertImageModal library={imageLibrary} format={resolvedImageFormat} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'table'}
    <InsertTableModal onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'table-editor' && tableGrid}
    <TableEditorModal grid={tableGrid} editing={foundTable !== null} onSave={saveTable} onClose={close} />
{:else if $insertDialogStore === 'data-table' && dataFiles}
    <DataTableModal store={dataFiles} syntax={tableSyntax} {activePath} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'figure-grid'}
    <FigureGridModal source={gridImageSource(imageLibrary, resolvedImageFormat, tableSyntax)} syntax={tableSyntax} documentText={$editorViewStore?.state.doc.toString() ?? ''} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'notation'}
    <NotationModal loadTexts={mathTexts} syntax={tableSyntax} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'new-drawing'}
    <PromptModal
        title="New drawing"
        label="Drawing title"
        icon="mdi:draw"
        value="Figure"
        confirmLabel="Create and insert"
        onsubmit={createDrawing}
        onclose={close}
    />
{:else if $insertDialogStore === 'document' && docId}
    <InsertDocumentModal currentDocId={docId} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'symbol'}
    <CharacterPickerModal title="Insert symbol" icon="mdi:omega" categories={symbolCategories} onPick={pickCharacter} onClose={close} />
{:else if $insertDialogStore === 'emoji'}
    <CharacterPickerModal title="Insert emoji" icon="mdi:emoticon-happy-outline" categories={emojiCategories} onPick={pickCharacter} onClose={close} />
{/if}
