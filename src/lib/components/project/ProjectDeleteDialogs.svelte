<script lang="ts">
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import { isPlaceholder, type ProjectFile } from '#lib/ts/drive/project-tree';
	import type { ProjectFiles } from '#lib/ts/editor/project-files.svelte';

	interface Props {
		project: ProjectFiles;
		file: ProjectFile | null;
		folder: string | null;
	}

	let { project, file = $bindable(), folder = $bindable() }: Props = $props();

	function deleteFile() {
		const chosen = file;
		file = null;
		if (chosen) void project.deleteFile(chosen);
	}

	function deleteFolder() {
		const chosen = folder;
		folder = null;
		if (chosen) void project.deleteFolder(chosen);
	}
</script>

{#if file}
	<ConfirmModal
		title="Delete file"
		message={`'${file.path}' will be permanently deleted from this project. This cannot be undone.`}
		confirmLabel="Delete"
		onconfirm={deleteFile}
		onclose={() => (file = null)}
	/>
{/if}

{#if folder}
	<ConfirmModal
		title="Delete folder"
		message={`'${folder}' and the ${project.inFolder(folder).filter((inside) => !isPlaceholder(inside.path)).length} file(s) inside it will be permanently deleted from this project. This cannot be undone.`}
		confirmLabel="Delete"
		onconfirm={deleteFolder}
		onclose={() => (folder = null)}
	/>
{/if}
