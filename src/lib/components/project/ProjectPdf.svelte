<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import PdfEditor from '#lib/components/pdf-editor/PdfEditor.svelte';
	import { userStore } from '#lib/ts/account/auth';
	import { projectPdfStorage } from '#lib/ts/drive/pdf-files';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';
	import { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import { downloadBlob } from '#lib/ts/preview/file-exports';

	let { projectId, file, canEdit, onSaved, onClose }: {
		projectId: string;
		file: ProjectFile;
		canEdit: boolean;
		onSaved: () => void;
		onClose: () => void;
	} = $props();

	const session = untrack(() => new PdfSession({ storage: projectPdfStorage(projectId, file), author: $userStore?.username ?? '', canEdit, onSaved }));
	let name = $derived(file.path.split('/').pop() ?? file.path);

	function saveBeforeUnload(event: BeforeUnloadEvent) {
		session.finishWriting();
		if (!session.hasUnsavedChanges) return;
		event.preventDefault();
		void session.save();
	}

	onMount(() => {
		void session.open();
		return () => void session.close();
	});
</script>

<svelte:window onbeforeunload={saveBeforeUnload} />

{#snippet closeButton()}
	<button type="button" onclick={onClose} title="Close" aria-label="Close" class="rounded p-1 text-lg text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
		<Icon icon="mdi:close" />
	</button>
{/snippet}

<PdfEditor {session} {name} wantsToEdit={canEdit} actions={closeButton} onExport={(file) => downloadBlob(new Blob([file.bytes], { type: file.mimeType }), file.name)} />
