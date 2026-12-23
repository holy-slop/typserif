<script lang="ts">
    import { goto } from '$app/navigation';
    import GitImportModal from '#lib/components/git/GitImportModal.svelte';
    import PromptModal from '#lib/components/PromptModal.svelte';
    import DocumentImportModal from './DocumentImportModal.svelte';
    import LanguagePicker from './LanguagePicker.svelte';
    import NewDrawingModal from './NewDrawingModal.svelte';
    import ZipImportModal from './ZipImportModal.svelte';
    import { templateParameter, type TemplateChoice } from '#lib/ts/drawing/templates';
    import { createDocument, createFolder, createProject, type CreateDialog } from '#lib/ts/drive/create-requests';
    import { createMarkdownFile, textFilePage } from '#lib/ts/drive/text-files';
    import { languageLabel, type DocumentLanguage } from '#lib/ts/editor/document-language';

    interface Props {
        dialog: CreateDialog | null;
        folderId: string | null;
        onchanged: () => void;
    }

    let { dialog = $bindable(), folderId, onchanged }: Props = $props();

    function close() {
        dialog = null;
    }

    async function create(typedName: string, request: (name: string) => Promise<string | null>) {
        const name = typedName.trim();
        if (!name) return;
        try {
            const address = await request(name);
            close();
            if (address) goto(address);
            else onchanged();
        } catch (error) {
            alert((error as Error).message);
        }
    }

    function createDrawing(title: string, template: TemplateChoice | null) {
        create(title, async (name) => {
            const page = `/drawing/${await createDocument(name, folderId, 'drawing')}`;
            return template ? `${page}?template=${encodeURIComponent(templateParameter(template))}` : page;
        });
    }

    function createInLanguage(kind: 'document' | 'project', title: string, language: DocumentLanguage) {
        create(title, async (name) =>
            kind === 'document' ? `/doc/${await createDocument(name, folderId, language)}` : `/project/${await createProject(name, folderId, language)}`
        );
    }

    function openProject(projectId: string) {
        goto(`/project/${projectId}`);
    }
</script>

{#if dialog?.kind === 'document' || dialog?.kind === 'project'}
    {@const { kind, language } = dialog}
    <PromptModal
        title={`Create ${languageLabel(language)} ${kind}`}
        label={kind === 'document' ? 'Document title' : 'Project name'}
        icon={kind === 'document' ? 'ph:file-plus' : 'ph:folder-star'}
        value={kind === 'document' ? 'Untitled Document' : 'Untitled Project'}
        confirmLabel="Create"
        onsubmit={(title) => createInLanguage(kind, title, language)}
        onclose={close}
    >
        <LanguagePicker bind:language={dialog.language} />
    </PromptModal>
{:else if dialog?.kind === 'folder'}
    <PromptModal
        title="Create folder"
        label="Folder name"
        icon="ph:folder-plus"
        value="New Folder"
        confirmLabel="Create"
        onsubmit={(typedName) =>
            create(typedName, async (name) => {
                await createFolder(name, folderId);
                return null;
            })}
        onclose={close}
    />
{:else if dialog?.kind === 'drawing'}
    <NewDrawingModal onCreate={createDrawing} onClose={close} />
{:else if dialog?.kind === 'markdown'}
    <PromptModal
        title="Create Markdown file"
        label="File name"
        icon="mdi:language-markdown-outline"
        value="Untitled"
        suffix=".md"
        onsubmit={(title) => create(title, async (name) => textFilePage(await createMarkdownFile(name, folderId)))}
        onclose={close}
    />
{:else if dialog?.kind === 'import-document'}
    <DocumentImportModal {folderId} onClose={close} />
{:else if dialog?.kind === 'import-zip'}
    <ZipImportModal {folderId} onimported={openProject} onclose={close} />
{:else if dialog?.kind === 'import-git'}
    <GitImportModal {folderId} onimported={openProject} onclose={close} />
{/if}
