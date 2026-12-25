function startDownload(url: string, fileName?: string) {
    const link = document.createElement('a');
    link.href = url;
    link.rel = 'noopener';
    if (fileName) link.download = fileName;
    document.body.appendChild(link);
    link.click();
    link.remove();
}

export function downloadFile(url: string, fileName: string) {
    startDownload(url, fileName);
}

export function downloadFolder(folderId: string) {
    startDownload(`/api/folders/${folderId}/download`);
}

export function downloadProject(projectId: string) {
    startDownload(`/api/projects/${projectId}/download`);
}
