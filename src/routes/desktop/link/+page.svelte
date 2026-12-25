<script lang="ts">
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import { brandingStore } from '#lib/ts/themes/branding';
    import { fetchUser, userStore } from '#lib/ts/account/auth';
    import { readError } from '#lib/ts/account/auth-options';
    import AuthShell from '#lib/components/auth/AuthShell.svelte';
    import OneTimeCode from '#lib/components/auth/OneTimeCode.svelte';
    import FormNotice from '#lib/components/auth/FormNotice.svelte';

    type LinkCode = { code: string; expires_in_seconds: number };

    let checkingSession = $state(true);
    let linkCode = $state<LinkCode | null>(null);
    let generating = $state(false);
    let errorMessage = $state('');

    async function generateCode() {
        generating = true;
        errorMessage = '';
        try {
            const res = await fetch('/api/desktop-link-codes', { method: 'POST' });
            if (!res.ok) throw new Error(await readError(res, 'Could not create a sign-in key.'));
            linkCode = await res.json();
        } catch (err) {
            errorMessage = (err as Error).message;
        }
        generating = false;
    }

    onMount(async () => {
        if (!$userStore) await fetchUser();
        if (!$userStore) {
            goto(`/login?redirect=${encodeURIComponent('/desktop/link')}`);
            return;
        }
        checkingSession = false;
        generateCode();
    });

</script>

<svelte:head>
    <title>Sign in to Typst Desktop - {$brandingStore.site_name}</title>
</svelte:head>

<AuthShell title="Sign in to Typst Desktop" subtitle="Enter this one-time key in the desktop app to finish signing in." icon="mdi:monitor-arrow-down">
    {#if checkingSession}
        <FormNotice tone="info">Checking your session...</FormNotice>
    {:else}
        <div class="space-y-4">
            <p class="text-center text-sm text-[var(--color-ink-muted)]">
                Signed in as <span class="font-semibold text-[var(--color-ink)]">{$userStore?.username}</span>
            </p>

            {#if errorMessage}
                <FormNotice>{errorMessage}</FormNotice>
            {/if}

            {#if linkCode}
                <OneTimeCode code={linkCode.code} lifetimeSeconds={linkCode.expires_in_seconds} label="key" renewing={generating} onRenew={generateCode} />
            {:else if generating}
                <FormNotice tone="info">Creating your key...</FormNotice>
            {/if}

            <p class="text-xs text-[var(--color-ink-muted)]">
                Only enter this key in Typst Desktop on your own computer. Anyone with the key can sign in to your account until it is used or expires. You can sign devices out from Settings, Devices.
            </p>
        </div>
    {/if}

    {#snippet footer()}
        <a href="/drive" class="font-bold text-[var(--color-accent)] hover:underline">Open your drive</a>
    {/snippet}
</AuthShell>
