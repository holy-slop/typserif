import { isMovable, moveEntries } from './bulk';
import type { DriveCategory, DriveEntry } from './filters';
import { entryKey, selectionKey, type DriveSelection } from './selection.svelte';
import { announceMoved, movedItems } from './undo';

interface DropPlace {
    selection: DriveSelection;
    selectedEntries: DriveEntry[];
    currentFolderId: string | null;
    targetFolderId: string | null;
    reload: () => void;
}

function droppedItem(event: DragEvent): { type: DriveCategory; id: string } | null {
    const text = event.dataTransfer?.getData('text/plain');
    if (!text) return null;
    try {
        const { type, id } = JSON.parse(text);
        return { type, id };
    } catch {
        return { type: 'document', id: text };
    }
}

export async function moveDroppedItems(event: DragEvent, { selection, selectedEntries, currentFolderId, targetFolderId, reload }: DropPlace) {
    const dropped = droppedItem(event);
    if (!dropped || !['document', 'file', 'project'].includes(dropped.type)) return;

    const key = selectionKey(dropped.type, dropped.id);
    const movesSelection = selection.count > 1 && selection.has(key);
    const known = selectedEntries.find((entry) => entryKey(entry) === key);
    const entries = movesSelection ? selectedEntries : [known ?? { category: dropped.type, item: { id: dropped.id } }];
    const moved = movedItems(entries.filter(isMovable), currentFolderId);
    const failed = await moveEntries(entries, targetFolderId);
    if (movesSelection) selection.clear();
    reload();
    if (failed > 0) alert(`${failed} ${failed === 1 ? 'item' : 'items'} could not be moved.`);
    else announceMoved(moved, reload);
}
