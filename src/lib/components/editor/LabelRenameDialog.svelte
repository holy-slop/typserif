<script lang="ts">
	import PromptModal from '#lib/components/PromptModal.svelte';
	import type { LabelTools } from '#lib/ts/editor/labels/label-tools.svelte';

	let { tools, label }: { tools: LabelTools; label: string } = $props();

	let problem = $state('');
	let uses = $state<{ uses: number; files: number } | null>(null);

	$effect(() => {
		tools.usesOf(label).then((found) => (uses = found), () => {});
	});

	async function rename(newLabel: string) {
		problem = '';
		try {
			await tools.rename(label, newLabel);
		} catch (error) {
			problem = (error as Error).message;
		}
	}
</script>

<PromptModal title="Rename label" label="New name" icon="mdi:tag-outline" value={label} confirmLabel="Rename" onsubmit={rename} onclose={() => (tools.renaming = null)}>
	{#if problem}
		<p class="text-sm text-[var(--color-danger)]">{problem}</p>
	{:else if uses}
		<p class="text-sm text-[var(--color-ink-muted)]">Used {uses.uses} {uses.uses === 1 ? 'time' : 'times'} in {uses.files} {uses.files === 1 ? 'file' : 'files'}. All of them change.</p>
	{/if}
</PromptModal>
