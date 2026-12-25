<script lang="ts">
    import { onMount } from 'svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';

    type ApiPermissions = { allow_review: boolean; allow_edits: boolean; allow_shared: boolean; allow_git: boolean; write_rate_limit: number; max_text_bytes: number };

    const PERMISSIONS_URL = '/api/admin/api-access/permissions';
    const BYTES_PER_MB = 1024 * 1024;

    let saved = $state<ApiPermissions | null>(null);
    let draft = $state<ApiPermissions | null>(null);
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(JSON.stringify(draft) !== JSON.stringify(saved));

    function apply(permissions: ApiPermissions) {
        saved = permissions;
        draft = { ...permissions };
    }

    async function request(options?: RequestInit): Promise<ApiPermissions> {
        const response = await fetch(PERMISSIONS_URL, options);
        if (!response.ok) throw new Error((await response.text()) || 'The API permissions could not be loaded.');
        return response.json();
    }

    onMount(async () => {
        try {
            apply(await request());
        } catch (error) {
            message = { kind: 'error', text: (error as Error).message };
        }
    });

    async function save() {
        saving = true;
        message = null;
        try {
            apply(await request({ method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(draft) }));
            message = { kind: 'success', text: 'Permissions saved.' };
        } catch (error) {
            message = { kind: 'error', text: (error as Error).message };
        }
        saving = false;
    }

    function discard() {
        if (saved) draft = { ...saved };
    }

    function setLargestText(megabytes: number) {
        if (draft) draft.max_text_bytes = Math.round(megabytes * BYTES_PER_MB);
    }
</script>

<SettingsCard title="Permissions" description="What API keys may do besides rendering and reading. People choose these scopes for each key, and their own role on an item still applies.">
    {#if draft}
        <SettingsRow label="Comments and suggestions" description="Allow keys with the review scope to comment and to suggest changes that people accept or reject.">
            <ToggleSwitch label="Comments and suggestions" bind:checked={draft.allow_review} />
        </SettingsRow>
        <SettingsRow label="Editing" description="Allow keys with the edit scope to create and change documents and projects, and to upload files.">
            <ToggleSwitch label="Editing" bind:checked={draft.allow_edits} />
        </SettingsRow>
        <SettingsRow label="Git" description="Allow keys with the git scope to import repositories, and to pull and push linked projects. The Git settings of this server still apply.">
            <ToggleSwitch label="Git" bind:checked={draft.allow_git} />
        </SettingsRow>
        <SettingsRow label="Shared items" description="Allow people to make keys that also reach items other people shared with them.">
            <ToggleSwitch label="Shared items" bind:checked={draft.allow_shared} />
        </SettingsRow>
        <SettingsRow label="Changes per minute" description="For each key, on top of the rate limit." forId="api-write-rate">
            <input id="api-write-rate" type="number" min="1" bind:value={draft.write_rate_limit} class="{inputClass} sm:!max-w-40" />
            <span class="text-xs text-[var(--color-ink-muted)]">/ min</span>
        </SettingsRow>
        <SettingsRow label="Largest text" description="The largest document or file a key may write." forId="api-max-text">
            <input
                id="api-max-text"
                type="number"
                min="0.1"
                max="20"
                step="0.1"
                value={Number((draft.max_text_bytes / BYTES_PER_MB).toFixed(2))}
                onchange={(event) => setLargestText(event.currentTarget.valueAsNumber || 0)}
                class="{inputClass} sm:!max-w-40"
            />
            <span class="text-xs text-[var(--color-ink-muted)]">MB</span>
        </SettingsRow>
    {/if}
    {#snippet footer()}
        {#if message}
            <p class="mr-auto text-xs font-medium {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
        {/if}
        <button onclick={discard} disabled={!hasChanges || saving} class={secondaryButtonClass}>Discard</button>
        <button onclick={save} disabled={!hasChanges || saving} class={primaryButtonClass}>{saving ? 'Saving...' : 'Save permissions'}</button>
    {/snippet}
</SettingsCard>
