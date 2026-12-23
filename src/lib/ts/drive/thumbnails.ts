export function thumbnailUrl(document: { id: string; updated_at: string }): string {
	return `/api/docs/${encodeURIComponent(document.id)}/thumbnail?version=${encodeURIComponent(document.updated_at)}`;
}
