<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import KeybindRecorder from '#lib/components/settings/KeybindRecorder.svelte';
    import { secondaryButtonClass } from '#lib/ts/ui/settings';
    import { editorSettingsStore, keybindModeOptions, type KeybindMode } from '#lib/ts/editor/settings';
    import { keybindActions, keybindGroups } from '#lib/ts/editor/keybinds/keybind-actions';
    import { defaultKeybindsFor, findConflicts, keybindProfilesStore, resetKeybinds, setKeybind, type KeybindConflict } from '#lib/ts/editor/keybinds/keybinds-store';

    const activeMode = $derived($editorSettingsStore.keybindMode);
    let chosenMode = $state<KeybindMode | null>(null);
    const mode = $derived(chosenMode ?? activeMode);
    const keybinds = $derived($keybindProfilesStore[mode]);
    const defaults = $derived(defaultKeybindsFor(mode));
    const conflicts = $derived(findConflicts(keybinds));
    const labels = new Map(keybindActions.map((action) => [action.id, action.label]));
    const modeLabel = (value: KeybindMode) => keybindModeOptions.find((option) => option.value === value)?.label ?? value;

    // Changing the keybind mode above shows that mode's keybinds.
    $effect(() => {
        activeMode;
        chosenMode = null;
    });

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
    description="Each keybind mode has its own shortcuts. Click a shortcut, then press the new keys. For a chord, press a second key right after the first. Tap a modifier twice for a double press. Escape cancels and Backspace removes the shortcut."
>
    <div class="px-5 py-3">
        <div class="flex gap-1 rounded-md bg-[var(--color-surface-sunken)] p-1" role="tablist" aria-label="Keybind mode">
            {#each keybindModeOptions as option (option.value)}
                <button
                    type="button"
                    role="tab"
                    aria-selected={mode === option.value}
                    onclick={() => (chosenMode = option.value)}
                    class="flex-1 rounded px-3 py-1.5 text-xs font-medium transition-colors {mode === option.value
                        ? 'bg-[var(--color-surface)] text-[var(--color-ink)] shadow-sm'
                        : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
                >
                    {option.label}{option.value === activeMode ? ' (in use)' : ''}
                </button>
            {/each}
        </div>
        {#if mode !== activeMode}
            <p class="mt-2 text-xs text-[var(--color-ink-muted)]">These shortcuts apply when the keybind mode is {modeLabel(mode)}.</p>
        {/if}
    </div>
    {#each keybindGroups as group (group.id)}
        <h3 class="bg-[var(--color-surface-muted)] px-5 py-2 text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">{group.label}</h3>
        {#each keybindActions.filter((action) => action.group === group.id) as action (action.id)}
            {@const isDefault = keybinds[action.id] === defaults[action.id]}
            <SettingsRow label={action.label} description={describe(conflicts.get(action.id))}>
                <KeybindRecorder
                    label={action.label}
                    value={keybinds[action.id]}
                    conflict={conflicts.has(action.id)}
                    onchange={(key) => setKeybind(action.id, key, mode)}
                />
                <button
                    type="button"
                    class="rounded-md p-1.5 text-[var(--color-ink-muted)] transition-colors hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] disabled:invisible"
                    disabled={isDefault}
                    title="Restore default"
                    aria-label="Restore default shortcut for {action.label}"
                    onclick={() => setKeybind(action.id, defaults[action.id], mode)}
                >
                    <Icon icon="mdi:restore" class="text-lg" />
                </button>
            </SettingsRow>
        {/each}
    {/each}
    {#snippet footer()}
        <button type="button" onclick={() => resetKeybinds(mode)} class={secondaryButtonClass}>Reset {modeLabel(mode)} keybinds</button>
    {/snippet}
</SettingsCard>
