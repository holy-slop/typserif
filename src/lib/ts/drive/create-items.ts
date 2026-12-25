export type NewItem = {
    label: string;
    description: string;
    icon: string;
    color: string;
    busy?: boolean;
    action: () => void;
};

type CreateHandlers = {
    latexEnabled: boolean;
    onNewDocument: () => void;
    onNewLatexDocument: () => void;
    onNewProject: () => void;
    onNewDrawing: () => void;
    onNewMarkdown: () => void;
    onNewFromTemplate: () => void;
    onNewFolder: () => void;
};

type ImportHandlers = {
    zipEnabled: boolean;
    /** Git imports make the user's own projects, so they are left out in folders shared with them. */
    canImportGit?: boolean;
    isImporting: boolean;
    onUploadFiles: () => void;
    onImport: () => void;
    onImportDocument: () => void;
    onImportZip: () => void;
    onImportGit: () => void;
};

export function driveCreateItems(handlers: CreateHandlers): NewItem[] {
    const latexDocument = { label: 'LaTeX document', description: 'LaTeX compiled with Tectonic', icon: 'mdi:sigma', color: 'text-teal-500', action: handlers.onNewLatexDocument };
    return [
        { label: 'Document', description: 'A Typst or LaTeX document', icon: 'mdi:file-document-outline', color: 'text-[var(--color-accent)]', action: handlers.onNewDocument },
        ...(handlers.latexEnabled ? [latexDocument] : []),
        { label: 'Project', description: 'Multi-file workspace', icon: 'mdi:text-box-multiple', color: 'text-indigo-500', action: handlers.onNewProject },
        { label: 'Drawing', description: 'Excalidraw sketch to draw together', icon: 'mdi:draw', color: 'text-orange-500', action: handlers.onNewDrawing },
        { label: 'Markdown file', description: 'Notes or a README with a live preview', icon: 'mdi:language-markdown-outline', color: 'text-emerald-500', action: handlers.onNewMarkdown },
        { label: 'From template', description: 'Start from a template on this server or Typst Universe', icon: 'mdi:view-grid-plus-outline', color: 'text-sky-500', action: handlers.onNewFromTemplate },
        { label: 'Folder', description: 'Organize your files', icon: 'mdi:folder-plus', color: 'text-yellow-500', action: handlers.onNewFolder }
    ];
}

export function driveImportItems(handlers: ImportHandlers): NewItem[] {
    const zipArchive = { label: 'ZIP archive', description: 'as a project', icon: 'mdi:folder-zip-outline', color: 'text-amber-500', action: handlers.onImportZip };
    const gitRepository = { label: 'Git repository', description: 'GitHub, GitLab, Git', icon: 'mdi:git', color: 'text-orange-500', action: handlers.onImportGit };
    return [
        { label: 'Files', description: 'PDF, CSV, Excel, LaTeX, images and any other', icon: 'mdi:file-upload-outline', color: 'text-emerald-500', action: handlers.onUploadFiles },
        { label: 'Convert to Typst', description: '.docx, .tex, .md, .html', icon: 'mdi:file-import', color: 'text-purple-500', busy: handlers.isImporting, action: handlers.onImport },
        { label: 'Word, Google Docs or Notion', description: 'as a project with pictures', icon: 'mdi:file-word-outline', color: 'text-blue-500', action: handlers.onImportDocument },
        ...(handlers.zipEnabled ? [zipArchive] : []),
        ...(handlers.canImportGit === false ? [] : [gitRepository])
    ];
}
