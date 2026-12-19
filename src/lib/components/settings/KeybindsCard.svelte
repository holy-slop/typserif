<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import KeybindRecorder from '#lib/components/settings/KeybindRecorder.svelte';
    import { secondaryButtonClass } from '#lib/ts/ui/settings';
    import { keybindActions, keybindGroups } from '#lib/ts/editor/keybinds/keybind-actions';
    import { defaultKeybinds, findConflicts, keybindsStore, resetKeybinds, setKeybind, type KeybindConflict } from '#lib/ts/editor/keybinds/keybinds-store';

    const conflicts = $derived(findConflicts($keybindsStore));
    const labels = new Map(keybindActions.map((action) => [action.id, action.label]));

    function describe(conflict: KeybindConflict | undefined) {
        if (!conflict) return undefined;
        const names = conflict.with.map((id) => labels.get(id)).join(', ');
        if (conflict.kind === 'shared') return `Shared with ${names}`;
        if (conflict.kind === 'blocks') return `Blocks ${names}, which ${conflict.with.length === 1 ? 'starts' : 'start'} with this shortcut`;
        return `Blocked by ${names}`;
    }
</script>

<SettingsCard
    title="Keybinds"
    description="Click a shortcut, then press the new keys. For a chord, press a second key right after the first. Tap a modifier twice for a double press. Escape cancels and Backspace removes the shortcut."
>
    {#each keybindGroups as group (group.id)}
        <h3 class="bg-[var(--color-surface-muted)] px-5 py-2 text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">{group.label}</h3>
        {#each keybindActions.filter((action) => action.group === group.id) as action (action.id)}
            {@const isDefault = $keybindsStore[action.id] === defaultKeybinds[action.id]}
            <SettingsRow label={action.label} description={describe(conflicts.get(action.id))}>
                <KeybindRecorder
                    label={action.label}
                    value={$keybindsStore[action.id]}
                    conflict={conflicts.has(action.id)}
                    onchange={(key) => setKeybind(action.id, key)}
                />
                <button
                    type="button"
                    class="rounded-md p-1.5 text-[var(--color-ink-muted)] transition-colors hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] disabled:invisible"
                    disabled={isDefault}
                    title="Restore default"
                    aria-label="Restore default shortcut for {action.label}"
                    onclick={() => setKeybind(action.id, defaultKeybinds[action.id])}
                >
                    <Icon icon="mdi:restore" class="text-lg" />
                </button>
            </SettingsRow>
        {/each}
    {/each}
    {#snippet footer()}
        <button type="button" onclick={resetKeybinds} class={secondaryButtonClass}>Reset keybinds</button>
    {/snippet}
</SettingsCard>
