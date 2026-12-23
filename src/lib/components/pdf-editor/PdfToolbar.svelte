<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';
	import { clearSelectedText, selectedText } from '#lib/ts/pdf-editor/text-selection';
	import { isTextMarkup, palette, strokeWidths, textSizes, tools, type Tool } from '#lib/ts/pdf-editor/tools';

	let { session }: { session: PdfSession } = $props();

	const buttonClass = 'rounded p-1.5 text-lg text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] disabled:opacity-40 disabled:hover:bg-transparent';
	const activeClass = 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]';
	const selectClass = 'rounded border border-[var(--color-line)] bg-[var(--color-surface)] py-0.5 pl-1.5 pr-6 text-xs text-[var(--color-ink)]';

	let styled = $derived(session.editing ?? session.selected);
	let kind = $derived(styled?.kind ?? session.tool);
	let color = $derived(styled?.color ?? session.style.color);
	let width = $derived(styled && 'width' in styled ? styled.width : session.style.width);
	let size = $derived(styled?.kind === 'text' ? styled.size : session.style.size);
	let hasWidth = $derived(['pen', 'rectangle', 'ellipse', 'line', 'arrow'].includes(kind));

	function keepSelection(event: MouseEvent) {
		event.preventDefault();
	}

	function chooseTool(tool: Tool) {
		const selected = isTextMarkup(tool) ? selectedText(session.pages) : [];
		if (isTextMarkup(tool) && selected.length > 0) session.markText(tool, selected);
		else session.useTool(tool);
		clearSelectedText();
	}
</script>

{#snippet divider()}
	<span class="mx-1 h-5 w-px bg-[var(--color-line)]"></span>
{/snippet}

<div role="toolbar" aria-label="PDF tools" class="flex flex-wrap items-center gap-0.5 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1">
	{#each tools as tool (tool.id)}
		<button type="button" title={tool.label} aria-label={tool.label} aria-pressed={session.tool === tool.id} onmousedown={keepSelection} onclick={() => chooseTool(tool.id)} class="{buttonClass} {session.tool === tool.id ? activeClass : ''}">
			<Icon icon={tool.icon} />
		</button>
	{/each}
	{@render divider()}
	{#each palette as option (option)}
		<button
			type="button"
			title="Color {option}"
			aria-label="Color {option}"
			aria-pressed={color === option}
			onmousedown={keepSelection}
			onclick={() => session.restyle({ color: option })}
			class="m-0.5 h-5 w-5 border border-black/20 {color === option ? 'outline outline-2 outline-offset-1 outline-[var(--color-accent)]' : ''}"
			style="background: {option};"
		></button>
	{/each}
	<input type="color" value={color} title="Other color" aria-label="Other color" onchange={(event) => session.restyle({ color: event.currentTarget.value })} class="ml-1 h-6 w-7 cursor-pointer border-0 bg-transparent p-0" />
	{#if hasWidth}
		<select value={width} aria-label="Line width" onchange={(event) => session.restyle({ width: Number(event.currentTarget.value) })} class={selectClass}>
			{#each strokeWidths as option (option)}
				<option value={option}>{option} pt</option>
			{/each}
		</select>
	{:else if kind === 'text'}
		<select value={size} aria-label="Text size" onchange={(event) => session.restyle({ size: Number(event.currentTarget.value) })} class={selectClass}>
			{#each textSizes as option (option)}
				<option value={option}>{option} pt</option>
			{/each}
		</select>
	{/if}
	{@render divider()}
	<button type="button" title="Undo" aria-label="Undo" disabled={!session.history.canUndo} onclick={() => session.undo()} class={buttonClass}>
		<Icon icon="mdi:undo" />
	</button>
	<button type="button" title="Redo" aria-label="Redo" disabled={!session.history.canRedo} onclick={() => session.redo()} class={buttonClass}>
		<Icon icon="mdi:redo" />
	</button>
	<button type="button" title="Delete selected" aria-label="Delete selected" disabled={!session.selectedId} onclick={() => session.selectedId && session.remove([session.selectedId])} class={buttonClass}>
		<Icon icon="mdi:trash-can-outline" />
	</button>
</div>
