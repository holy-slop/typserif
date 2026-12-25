<script lang="ts">
	import type { WordBlock, WordParagraph } from '#lib/ts/file-view/word-document';

	let { blocks }: { blocks: WordBlock[] } = $props();

	const HEADING_SIZES = ['', 'text-2xl', 'text-xl', 'text-lg', 'text-base', 'text-base', 'text-base'];

	function paragraphClass(paragraph: WordParagraph) {
		if (paragraph.headingLevel > 0) return `mt-6 mb-2 font-semibold ${HEADING_SIZES[paragraph.headingLevel]}`;
		return paragraph.isListItem ? 'ml-6 list-item list-disc' : 'my-3 min-h-4';
	}
</script>

<article class="mx-auto w-full max-w-4xl px-8 py-6 text-sm leading-relaxed text-[var(--color-ink)]">
	{#each blocks as block, index (index)}
		{#if block.kind === 'table'}
			<div class="my-4 overflow-x-auto">
				<table class="border-collapse">
					<tbody>
						{#each block.rows as row, rowIndex (rowIndex)}
							<tr>
								{#each row as cell, column (column)}
									<td class="whitespace-pre-wrap border border-[var(--color-line)] px-2.5 py-1.5 align-top">{cell}</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{:else}
			<div
				class="whitespace-pre-wrap break-words {paragraphClass(block)}"
				role={block.headingLevel > 0 ? 'heading' : undefined}
				aria-level={block.headingLevel || undefined}
			>{#each block.runs as run, runIndex (runIndex)}<span class:font-semibold={run.bold} class:italic={run.italic}>{run.text}</span>{/each}</div>
		{/if}
	{/each}
</article>
