import type { Extension } from '@codemirror/state';
import { commentsSidebarOpen } from '../store';
import { activeThreadStore, startCommentOnSelection } from './comments';
import { activeSuggestionStore } from './suggestions';
import { commentMarks } from '../editor/comment-marks';
import { suggestionMarks } from '../editor/suggestion-marks';
import { isLiveDraftSuggestion } from './suggestion-drafts';
import { isRemoteDraftId } from './live';
import { editorShortcuts } from '../editor/keybind-extension';

export function openThread(commentId: string) {
    activeThreadStore.set(commentId);
    commentsSidebarOpen.set(true);
}

function openSuggestion(suggestionId: string) {
    if (isLiveDraftSuggestion(suggestionId) || isRemoteDraftId(suggestionId)) return;
    activeSuggestionStore.set(suggestionId);
    commentsSidebarOpen.set(true);
}

export function reviewExtensions(): Extension[] {
    return [
        commentMarks(openThread),
        suggestionMarks(openSuggestion),
        editorShortcuts({
            addComment: () => {
                startCommentOnSelection();
                return true;
            }
        })
    ];
}
