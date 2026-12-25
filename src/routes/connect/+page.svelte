<script lang="ts">
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import { brandingStore } from '#lib/ts/themes/branding';
    import { fetchUser, userStore } from '#lib/ts/account/auth';
    import { createConnectCode, fetchOwnLimits, type ConnectCode, type NewKeyRequest, type OwnLimits } from '#lib/ts/account/api-keys';
    import UserAvatar from '#lib/components/UserAvatar.svelte';
    import AuthShell from '#lib/components/auth/AuthShell.svelte';
    import FormNotice from '#lib/components/auth/FormNotice.svelte';
    import OneTimeCode from '#lib/components/auth/OneTimeCode.svelte';
    import CreateKeyForm from '#lib/components/settings/api-keys/CreateKeyForm.svelte';

    let limits = $state<OwnLimits | null>(null);
    let approved = $state<{ request: NewKeyRequest; code: ConnectCode } | null>(null);
    let renewing = $state(false);
    let errorMessage = $state('');

    let atKeyLimit = $derived(limits !== null && limits.key_count >= limits.max_keys);

    async function approve(request: NewKeyRequest) {
        approved = { request, code: await createConnectCode(request) };
    }

    async function renew() {
        if (!approved) return;
        renewing = true;
        errorMessage = '';
        try {
            await approve(approved.request);
        } catch (error) {
            errorMessage = (error as Error).message;
        }
        renewing = false;
    }

    onMount(async () => {
        if (!$userStore) await fetchUser();
        if (!$userStore) {
            goto(`/login?redirect=${encodeURIComponent('/connect')}`);
            return;
        }
        try {
            limits = await fetchOwnLimits();
        } catch (error) {
            errorMessage = (error as Error).message;
        }
    });
</script>

<svelte:head>
    <title>Connect an app - {$brandingStore.site_name}</title>
</svelte:head>

<AuthShell
    title="Connect an app"
    subtitle={approved ? 'Enter this one-time code in the app to finish.' : 'Choose what the app may do. You then get a one-time code to enter in the app.'}
    icon="mdi:connection"
    wide={!approved}
>
    <div class="space-y-6">
        {#if $userStore}
            <div class="flex items-center gap-3 rounded-md bg-[var(--color-surface-muted)] px-3 py-2.5">
                <UserAvatar sizeClass="h-8 w-8" textClass="text-sm" />
                <p class="min-w-0 text-sm text-[var(--color-ink-muted)]">
                    Connecting to the account <span class="font-semibold text-[var(--color-ink)]">{$userStore.username}</span>
                </p>
            </div>
        {/if}
        {#if errorMessage}
            <FormNotice>{errorMessage}</FormNotice>
        {/if}

        {#if approved}
            <OneTimeCode code={approved.code.code} lifetimeSeconds={approved.code.expires_in_seconds} label="code" {renewing} onRenew={renew} />
            <p class="text-xs text-[var(--color-ink-muted)]">
                Only enter this code in an app you started yourself. Whoever enters it gets the access you just allowed. Never send it to anyone, even if they ask for it.
            </p>
            <p class="text-xs text-[var(--color-ink-muted)]">To remove the app later, delete "{approved.request.name}" in Settings, API Keys.</p>
        {:else if limits && !limits.api_enabled}
            <FormNotice>API access is turned off for your account.</FormNotice>
        {:else if atKeyLimit}
            <FormNotice>You have reached your limit of API keys. Delete one in Settings, API Keys to connect another app.</FormNotice>
        {:else if limits}
            <CreateKeyForm purpose="connection" maxRateLimit={limits.rate_limit} allowedScopes={limits.scopes} allowShared={limits.allow_shared} onSubmit={approve} />
        {:else if !errorMessage}
            <FormNotice tone="info">Loading...</FormNotice>
        {/if}
    </div>

    {#snippet footer()}
        <a href="/settings" class="font-bold text-[var(--color-accent)] hover:underline">Open your settings</a>
    {/snippet}
</AuthShell>
