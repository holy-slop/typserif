<script lang="ts">
    import { keyLabels } from '#lib/ts/editor/keybinds/key-format';
    import { BindingRecorder, CHORD_WAIT_MS } from '#lib/ts/editor/keybinds/binding-recorder';
    import { suspendShortcuts } from '#lib/ts/editor/keybinds/shortcut-manager';

    let { label, value, conflict, onchange }: {
        label: string;
        value: string;
        conflict: boolean;
        onchange: (key: string) => void;
    } = $props();

    let recorder = $state<BindingRecorder | null>(null);
    let first = $state<string | null>(null);
    let resume: (() => void) | null = null;
    let chordTimer: ReturnType<typeof setTimeout> | undefined;

    const strokes = $derived(keyLabels(value));
    const firstStroke = $derived(first ? keyLabels(first)[0] : []);

    function start() {
        recorder = new BindingRecorder();
        first = null;
        resume = suspendShortcuts();
    }

    function stop() {
        clearTimeout(chordTimer);
        recorder = null;
        first = null;
        resume?.();
        resume = null;
    }

    function commit(binding: string) {
        onchange(binding);
        stop();
    }

    function finish() {
        if (first) commit(first);
        else stop();
    }

    function record(event: KeyboardEvent) {
        if (!recorder) return;
        event.preventDefault();
        event.stopPropagation();

        const result = recorder.handle(event);
        if (result.kind === 'cancel') stop();
        else if (result.kind === 'clear') commit('');
        else if (result.kind === 'commit') commit(result.binding);
        else if (result.kind === 'waiting') {
            first = result.binding;
            chordTimer = setTimeout(() => commit(result.binding), CHORD_WAIT_MS);
        }
    }

    $effect(() => stop);
</script>

{#snippet keys(parts: string[])}
    <span class="flex items-center gap-1">
        {#each parts as part, index (index)}
            <kbd
                class="rounded border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-1.5 py-0.5 font-mono text-xs
                    {conflict && !recorder ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink)]'}"
            >{part}</kbd>
        {/each}
    </span>
{/snippet}

<button
    type="button"
    class="flex min-h-9 min-w-36 items-center justify-center gap-2 rounded-md border px-3 py-1.5 transition-colors
        {recorder
        ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]'
        : conflict
          ? 'border-[var(--color-danger)] hover:bg-[var(--color-surface-sunken)]'
          : 'border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)]'}"
    title={conflict ? 'This shortcut clashes with another action' : 'Click to change'}
    aria-label="Change shortcut for {label}"
    onclick={() => (recorder ? finish() : start())}
    onkeydown={record}
    onkeyup={record}
    onblur={finish}
>
    {#if recorder && first}
        {@render keys(firstStroke)}
        <span class="text-xs font-medium text-[var(--color-accent)]">then...</span>
    {:else if recorder}
        <span class="text-xs font-medium text-[var(--color-accent)]">Press keys...</span>
    {:else if strokes.length > 0}
        {#each strokes as stroke, index (index)}
            {#if index > 0}
                <span class="text-xs text-[var(--color-ink-muted)]">then</span>
            {/if}
            {@render keys(stroke)}
        {/each}
    {:else}
        <span class="text-xs text-[var(--color-ink-muted)]">Not set</span>
    {/if}
</button>
