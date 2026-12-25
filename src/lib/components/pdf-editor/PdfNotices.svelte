<script lang="ts">
	import type { PdfSession } from '#lib/ts/pdf-editor/pdf-session.svelte';

	let { session, wantsToEdit }: { session: PdfSession; wantsToEdit: boolean } = $props();

	const buttonClass = 'rounded border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-0.5 text-xs font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]';
</script>

{#snippet notice(text: string, actions: { label: string; run: () => void }[])}
	<div role="alert" class="flex flex-wrap items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface-sunken)] px-3 py-1.5 text-xs text-[var(--color-ink)]">
		<span class="min-w-0 flex-1">{text}</span>
		{#each actions as action (action.label)}
			<button type="button" class={buttonClass} onclick={action.run}>{action.label}</button>
		{/each}
	</div>
{/snippet}

{#if session.saveState === 'conflict'}
	{@render notice('This PDF was changed somewhere else, so your changes were not saved.', [
		{ label: 'Keep my version', run: () => session.overwrite() },
		{ label: 'Load the other version', run: () => session.open() }
	])}
{:else if session.saveState === 'failed'}
	{@render notice(`The PDF could not be saved. ${session.saveProblem}`, [{ label: 'Try again', run: () => session.save() }])}
{:else if session.viewOnlyReason}
	{@render notice(session.viewOnlyReason, [])}
{:else if session.isSigned && wantsToEdit}
	{@render notice('This PDF is signed. Changing it makes the signature invalid.', [{ label: 'Edit anyway', run: () => session.allowSignedEditing() }])}
{/if}
