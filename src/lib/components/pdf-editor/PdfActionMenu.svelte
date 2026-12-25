<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { PdfAction, PdfMenu } from '#lib/ts/pdf-editor/pdf-actions';

	let { menu, onClose }: { menu: PdfMenu; onClose: () => void } = $props();

	const EDGE_GAP = 8;

	let width = $state(0);
	let height = $state(0);
	let left = $derived(Math.max(EDGE_GAP, Math.min(menu.x, window.innerWidth - width - EDGE_GAP)));
	let top = $derived(Math.max(EDGE_GAP, Math.min(menu.y, window.innerHeight - height - EDGE_GAP)));

	function choose(action: PdfAction) {
		onClose();
		action.run();
	}
</script>

<div
	data-pdf-menu
	role="menu"
	tabindex="-1"
	bind:offsetWidth={width}
	bind:offsetHeight={height}
	onmousedown={(event) => event.preventDefault()}
	oncontextmenu={(event) => event.preventDefault()}
	class="fixed z-50 flex rounded border border-[var(--color-line)] bg-[var(--color-surface)] p-1 text-[var(--color-ink)] shadow-lg {menu.isList ? 'min-w-40 flex-col' : 'gap-0.5'}"
	style="left: {left}px; top: {top}px;"
>
	{#each menu.actions as action (action.label)}
		<button
			type="button"
			role="menuitem"
			title={menu.isList ? undefined : action.label}
			aria-label={action.label}
			onclick={() => choose(action)}
			class="flex items-center gap-2 rounded hover:bg-[var(--color-surface-sunken)] {menu.isList ? 'px-2 py-1 text-left text-xs' : 'p-1.5 text-lg'}"
		>
			<Icon icon={action.icon} class={menu.isList ? 'text-base' : ''} />
			{#if menu.isList}{action.label}{/if}
		</button>
	{/each}
</div>
