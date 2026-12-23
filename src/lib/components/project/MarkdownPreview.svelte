<script lang="ts">
	import type * as Y from 'yjs';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import MarkdownArticle from '#lib/components/markdown/MarkdownArticle.svelte';
	import { documentZoomStore } from '#lib/ts/store';
	import { renderMarkdown, type ImageResolver } from '#lib/ts/editor/markdown-preview';

	const RENDER_DELAY_MS = 150;

	let { text, path, resolveImage }: { text: Y.Text; path: string; resolveImage?: ImageResolver } = $props();

	let source = $state('');
	let html = $derived(renderMarkdown(source, resolveImage));

	$effect(() => {
		let timer: number | undefined;
		const update = () => {
			window.clearTimeout(timer);
			timer = window.setTimeout(() => (source = text.toString()), RENDER_DELAY_MS);
		};
		source = text.toString();
		text.observe(update);
		return () => {
			window.clearTimeout(timer);
			text.unobserve(update);
		};
	});
</script>

<div class="flex h-full min-h-0 flex-col">
	<div class="flex items-center gap-2 border-b border-[var(--color-line)] px-3 py-1.5 text-[var(--color-ink-muted)]">
		<Icon icon="mdi:language-markdown-outline" class="text-base flex-shrink-0" />
		<span class="min-w-0 flex-1 truncate text-sm text-[var(--color-ink)]" title={path}>{path}</span>
		<span class="text-xs">Markdown preview</span>
	</div>
	<div class="min-h-0 flex-1 overflow-auto px-8 py-6">
		{#if source.trim()}
			<MarkdownArticle {html} zoom={$documentZoomStore / 100} />
		{:else}
			<p class="text-center text-sm text-[var(--color-ink-muted)]">This file is empty.</p>
		{/if}
	</div>
</div>
