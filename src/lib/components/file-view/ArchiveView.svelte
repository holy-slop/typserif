<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ZipItem } from '#lib/ts/data-table/zip-reader';

	let { items }: { items: ZipItem[] } = $props();

	const UNITS = ['B', 'KB', 'MB', 'GB'];

	let files = $derived(items.filter((item) => !item.name.endsWith('/')).sort((first, second) => first.name.localeCompare(second.name)));

	function sizeLabel(bytes: number) {
		const unit = Math.min(UNITS.length - 1, Math.floor(Math.log2(Math.max(bytes, 1)) / 10));
		return `${(bytes / 1024 ** unit).toFixed(unit === 0 ? 0 : 1)} ${UNITS[unit]}`;
	}
</script>

<div class="px-6 py-4 text-sm text-[var(--color-ink)]">
	<p class="pb-2 text-xs text-[var(--color-ink-muted)]">{files.length} {files.length === 1 ? 'file' : 'files'}</p>
	<ul>
		{#each files as file (file.name)}
			<li class="flex items-center gap-2 border-b border-[var(--color-line)] py-1.5">
				<Icon icon="mdi:file-outline" class="shrink-0 text-base text-[var(--color-ink-muted)]" />
				<span class="min-w-0 flex-1 truncate" title={file.name}>{file.name}</span>
				<span class="shrink-0 text-xs tabular-nums text-[var(--color-ink-muted)]">{sizeLabel(file.size)}</span>
			</li>
		{/each}
	</ul>
</div>
