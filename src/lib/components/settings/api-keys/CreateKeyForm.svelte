<script lang="ts">
    import { untrack, type Snippet } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass } from '#lib/ts/ui/settings';
    import { API_SCOPES, EXPIRY_CHOICES, type KeyItemChoice, type NewKeyRequest } from '#lib/ts/account/api-keys';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';
    import KeyItemPicker from './KeyItemPicker.svelte';
    import ScopePicker from './ScopePicker.svelte';

    type Props = { maxRateLimit: number; allowedScopes: string[]; allowShared: boolean; purpose?: 'key' | 'connection'; onSubmit: (request: NewKeyRequest) => Promise<void> };

    let { maxRateLimit, allowedScopes, allowShared, purpose = 'key', onSubmit }: Props = $props();

    let hasBlockedOptions = $derived(!allowShared || API_SCOPES.some((scope) => !allowedScopes.includes(scope.id)));

    const CONNECTION_DAYS = 90;

    let isConnection = $derived(purpose === 'connection');
    let name = $state('');
    let scopes = $state<string[]>(untrack(() => (purpose === 'connection' ? ['render', 'read'] : ['render'])));
    let expiresInDays = $state(untrack(() => (purpose === 'connection' ? CONNECTION_DAYS : 0)));
    let customRateLimit = $state<number | null>(null);
    let includeShared = $state(false);
    let onlyChosenItems = $state(false);
    let chosenItems = $state<KeyItemChoice[]>([]);
    let error = $state('');
    let creating = $state(false);
    let showMoreOptions = $state(false);

    let missingItems = $derived(onlyChosenItems && chosenItems.length === 0);

    async function submit(e: Event) {
        e.preventDefault();
        creating = true;
        error = '';
        try {
            await onSubmit({
                name: name.trim(),
                scopes,
                expires_in_days: expiresInDays || null,
                rate_limit: customRateLimit || null,
                include_shared: allowShared && includeShared,
                items: onlyChosenItems ? chosenItems.map(({ kind, id }) => ({ kind, id })) : null
            });
        } catch (problem) {
            error = (problem as Error).message || 'Network error.';
        }
        creating = false;
    }
</script>

{#snippet itemOption(label: string, description: string, control: Snippet)}
    <div class="flex items-center gap-3 px-3 py-2.5">
        <div class="min-w-0 flex-1">
            <p class="text-sm font-medium text-[var(--color-ink)]">{label}</p>
            <p class="text-xs text-[var(--color-ink-muted)]">{description}</p>
        </div>
        {@render control()}
    </div>
{/snippet}

{#snippet sharedSwitch()}
    <ToggleSwitch label="Items shared with you" bind:checked={includeShared} disabled={!allowShared} />
{/snippet}

{#snippet chosenSwitch()}
    <ToggleSwitch label="Only chosen items" bind:checked={onlyChosenItems} />
{/snippet}

<form onsubmit={submit} class="space-y-6 {isConnection ? '' : 'rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] p-5'}">
    <div>
        <label for="new-key-name" class="block text-sm font-medium text-[var(--color-ink)]">{isConnection ? 'App name' : 'Key name'}</label>
        <input id="new-key-name" type="text" required bind:value={name} aria-describedby="new-key-name-hint" placeholder={isConnection ? 'e.g. Claude on my laptop' : 'e.g. CI pipeline'} class="{inputClass} sm:!max-w-none mt-2" />
        <p id="new-key-name-hint" class="mt-1.5 text-xs text-[var(--color-ink-muted)]">{isConnection ? 'Shown in your settings and next to changes the app makes.' : 'A label to recognise where this key is used.'}</p>
    </div>

    <ScopePicker title={isConnection ? 'What the app may do' : 'Scopes'} bind:selected={scopes} {allowedScopes} />

    <fieldset>
        <legend class="text-sm font-medium text-[var(--color-ink)]">{isConnection ? 'Where the app may do it' : 'Items'}</legend>
        <div class="mt-2 divide-y divide-[var(--color-line)] rounded-md border border-[var(--color-line)]">
            {@render itemOption('Items shared with you', allowShared ? 'Include what other people shared with you.' : 'Turned off on this server.', sharedSwitch)}
            <div>
                {@render itemOption('Only chosen items', 'Limit access to documents, projects and folders you pick.', chosenSwitch)}
                {#if onlyChosenItems}
                    <div class="px-3 pb-3">
                        <KeyItemPicker bind:chosen={chosenItems} />
                    </div>
                {/if}
            </div>
        </div>
    </fieldset>

    {#if hasBlockedOptions}
        <p class="text-xs text-[var(--color-ink-muted)]">An administrator can turn on the missing options in Site Settings, under API Access.</p>
    {/if}

    <div>
        <label for="new-key-expiry" class="block text-sm font-medium text-[var(--color-ink)]">{isConnection ? 'Access ends' : 'Expires'}</label>
        <select id="new-key-expiry" bind:value={expiresInDays} class="{inputClass} sm:!max-w-none mt-2">
            {#each EXPIRY_CHOICES as choice (choice.days)}
                <option value={choice.days}>{choice.label}</option>
            {/each}
        </select>
    </div>

    <details bind:open={showMoreOptions}>
        <summary class="cursor-pointer text-sm font-medium text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]">More options</summary>
        <div class="mt-3">
            <label for="new-key-rate" class="block text-sm font-medium text-[var(--color-ink)]">Requests per minute</label>
            <input id="new-key-rate" type="number" min="1" max={maxRateLimit} bind:value={customRateLimit} oninvalid={() => (showMoreOptions = true)} placeholder={`Account limit (${maxRateLimit})`} class="{inputClass} sm:!max-w-none mt-2" />
        </div>
    </details>

    <div class="space-y-3">
        {#if error}
            <p role="alert" class="text-sm text-[var(--color-danger)]">{error}</p>
        {/if}
        <button type="submit" disabled={creating || !name.trim() || scopes.length === 0 || missingItems} class="{primaryButtonClass} {isConnection ? 'w-full justify-center py-2.5' : 'ml-auto flex'}">
            <Icon icon={creating ? 'mdi:loading' : 'mdi:key-plus'} class="text-base {creating ? 'animate-spin' : ''}" />
            {creating ? 'Creating...' : isConnection ? 'Allow and get a code' : 'Create key'}
        </button>
    </div>
</form>
