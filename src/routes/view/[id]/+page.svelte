<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import FileContentView from '#lib/components/file-view/FileContentView.svelte';
	import { userStore } from '#lib/ts/account/auth';
	import { useItemWorkspace } from '#lib/ts/account/workspace';
	import { isDataName } from '#lib/ts/data-table/data-file';
	import { fileViewPage } from '#lib/ts/drive/file-pages';
	import { fileDataUrl } from '#lib/ts/drive/item-info';
	import { loadFileDetails, type FileDetails } from '#lib/ts/drive/pdf-files';
	import { driveUrl } from '#lib/ts/drive/folder-location';
	import { recordOpened } from '#lib/ts/drive/recent';
	import { textFilePage } from '#lib/ts/drive/text-files';
	import { isArchiveName, isWordName } from '#lib/ts/file-view/file-content';

	const fileId = page.params.id ?? '';

	let file = $state.raw<FileDetails | null>(null);
	let problem = $state('');

	function iconFor(name: string) {
		if (isDataName(name)) return 'mdi:table';
		if (isWordName(name)) return 'mdi:file-word-outline';
		return isArchiveName(name) ? 'mdi:folder-zip-outline' : 'mdi:file-outline';
	}

	async function openFile() {
		try {
			const details = await loadFileDetails(fileId);
			useItemWorkspace(fileViewPage(fileId), details, $userStore?.id);
			file = details;
			recordOpened('file', fileId);
		} catch (error) {
			problem = (error as Error).message;
		}
	}

	async function readBytes(details: FileDetails) {
		const response = await fetch(fileDataUrl(details));
		if (!response.ok) throw new Error('The file could not be read.');
		return new Uint8Array(await response.arrayBuffer());
	}

	onMount(openFile);
</script>

<svelte:head>
	<title>{file?.name ?? 'File'}</title>
</svelte:head>

<div class="flex h-screen flex-col bg-[var(--color-surface)]">
	<header class="flex items-center gap-2 border-b border-[var(--color-line)] px-4 py-2">
		<a href={driveUrl(file)} title="Back to the drive" aria-label="Back to the drive" class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
			<Icon icon="mdi:arrow-left" class="text-lg" />
		</a>
		{#if file}
			<Icon icon={iconFor(file.name)} class="shrink-0 text-xl text-[var(--color-accent)]" />
			<h1 class="min-w-0 flex-1 truncate px-1 font-semibold" title={file.name}>{file.name}</h1>
			<a href={fileDataUrl(file)} download={file.name} title="Download" aria-label="Download" class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
				<Icon icon="mdi:download" class="text-lg" />
			</a>
		{/if}
	</header>
	<main class="flex min-h-0 flex-1">
		{#if file}
			{@const details = file}
			<FileContentView name={details.name} loadBytes={() => readBytes(details)} onText={() => goto(textFilePage(fileId), { replaceState: true })} />
		{:else}
			<div class="flex flex-1 flex-col items-center justify-center gap-3 text-[var(--color-ink-muted)]">
				<Icon icon={problem ? 'mdi:file-alert-outline' : 'mdi:loading'} class="text-3xl {problem ? '' : 'animate-spin'}" />
				<p class="text-sm">{problem}</p>
			</div>
		{/if}
	</main>
</div>
