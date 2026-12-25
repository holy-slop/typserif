<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { API_SCOPES } from '#lib/ts/account/api-keys';

    let { title, selected = $bindable(), allowedScopes }: { title: string; selected: string[]; allowedScopes: string[] } = $props();

    function toggle(scope: string) {
        selected = selected.includes(scope) ? selected.filter((item) => item !== scope) : [...selected, scope];
    }
</script>

<fieldset>
    <legend class="text-sm font-medium text-[var(--color-ink)]">{title}</legend>
    <div class="mt-2 divide-y divide-[var(--color-line)] overflow-hidden rounded-md border border-[var(--color-line)]">
        {#each API_SCOPES as scope (scope.id)}
            {@const isAllowed = allowedScopes.includes(scope.id)}
            {@const isSelected = selected.includes(scope.id)}
            <label
                class="flex items-center gap-3 px-3 py-2.5 transition-colors has-[:focus-visible]:outline-2 has-[:focus-visible]:-outline-offset-2 has-[:focus-visible]:outline-[var(--color-accent)] {isAllowed
                    ? 'cursor-pointer hover:bg-[var(--color-surface-muted)]'
                    : 'cursor-not-allowed opacity-50'}"
            >
                <span
                    class="flex h-9 w-9 flex-shrink-0 items-center justify-center rounded-md transition-colors {isSelected
                        ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
                        : 'bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]'}"
                >
                    <Icon icon={scope.icon} class="text-lg" />
                </span>
                <span class="min-w-0 flex-1">
                    <span class="block text-sm font-medium text-[var(--color-ink)]">{scope.label}</span>
                    <span class="block text-xs text-[var(--color-ink-muted)]">{scope.description}{isAllowed ? '' : ' Turned off on this server.'}</span>
                </span>
                <input type="checkbox" disabled={!isAllowed} checked={isSelected} onchange={() => toggle(scope.id)} class="h-4 w-4 flex-shrink-0 accent-[var(--color-accent)]" />
            </label>
        {/each}
    </div>
</fieldset>
