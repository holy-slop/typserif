<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import type { BeforeNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import PdfEditor from '#lib/components/pdf-editor/PdfEditor.svelte';
	import { userStore } from '#lib/ts/account/auth';
	import { useItemWorkspace } from '#lib/ts/account/workspace';
	import { drivePdfStorage, loadFileDetails, pdfFilePage } from '#lib/ts/drive/pdf-files';
	import { driveUrl } from '#lib/ts/drive/folder-location';
	import { recordOpened } from '#lib/ts/drive/recent';
	import { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import { downloadBlob } from '#lib/ts/preview/file-exports';

	const fileId = page.params.id ?? '';

	let session = $state.raw<PdfSession | null>(null);
	let name = $state('PDF');
	let canEdit = $state(false);
	let driveHref = $state('/drive');
	let problem = $state('');
	let closed = false;

	async function openFile() {
		try {
			const file = await loadFileDetails(fileId);
			if (closed) return;
			name = file.name;
			driveHref = driveUrl(file);
			recordOpened('file', fileId);
			canEdit = file.effective_role !== 'viewer';
			useItemWorkspace(pdfFilePage(fileId), file, $userStore?.id);
			session = new PdfSession({ storage: drivePdfStorage(fileId, file.name), author: $userStore?.username ?? '', canEdit });
			await session.open();
		} catch (error) {
			problem = (error as Error).message;
		}
	}

	function saveBeforeLeaving(navigation: BeforeNavigate) {
		session?.finishWriting();
		if (!session?.hasUnsavedChanges) return;
		const needsAnswer = session.saveState === 'conflict' || session.saveState === 'failed';
		if (navigation.type === 'leave') {
			void session.save();
			navigation.cancel();
		} else if (needsAnswer && !confirm('Your latest changes are not saved. Leave anyway?')) {
			navigation.cancel();
		}
	}

	beforeNavigate(saveBeforeLeaving);

	onMount(() => {
		openFile();
		return () => {
			closed = true;
			void session?.close();
		};
	});
</script>

<svelte:head>
	<title>{name}</title>
</svelte:head>

{#snippet backLink()}
	<a href={driveHref} title="Back to the drive" aria-label="Back to the drive" class="rounded p-1 text-lg text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
		<Icon icon="mdi:arrow-left" />
	</a>
{/snippet}

<div class="h-screen">
	{#if session}
		<PdfEditor {session} {name} wantsToEdit={canEdit} before={backLink} onExport={(file) => downloadBlob(new Blob([file.bytes], { type: file.mimeType }), file.name)} />
	{:else}
		<div class="flex h-full flex-col items-center justify-center gap-3 text-[var(--color-ink-muted)]">
			<Icon icon={problem ? 'mdi:file-alert-outline' : 'mdi:loading'} class="text-3xl {problem ? '' : 'animate-spin'}" />
			{#if problem}
				<p class="text-sm">{problem}</p>
				<a href={driveHref} class="text-sm font-medium text-[var(--color-accent)] hover:underline">Back to the drive</a>
			{/if}
		</div>
	{/if}
</div>
