<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';

    let { code, lifetimeSeconds, label, renewing = false, onRenew }: {
        code: string;
        lifetimeSeconds: number;
        label: string;
        renewing?: boolean;
        onRenew: () => void;
    } = $props();

    let secondsLeft = $state(0);
    let copied = $state(false);

    let expired = $derived(secondsLeft <= 0);
    let timeLeftLabel = $derived(`${Math.floor(secondsLeft / 60)}:${String(secondsLeft % 60).padStart(2, '0')}`);

    $effect(() => {
        const endsAt = code ? Date.now() + lifetimeSeconds * 1000 : 0;
        secondsLeft = lifetimeSeconds;
        copied = false;
        const countdown = setInterval(() => {
            secondsLeft = Math.max(0, Math.ceil((endsAt - Date.now()) / 1000));
        }, 1000);
        return () => clearInterval(countdown);
    });

    async function copyCode() {
        await navigator.clipboard.writeText(code);
        copied = true;
        setTimeout(() => (copied = false), 2000);
    }
</script>

<div class="space-y-4">
    <div class="rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-5 text-center">
        <p class="font-mono text-3xl font-bold tracking-[0.3em] {expired ? 'text-[var(--color-ink-muted)] line-through' : 'text-[var(--color-ink)]'}" aria-live="polite">
            {code}
        </p>
        <p class="mt-2 text-xs text-[var(--color-ink-muted)]">
            {expired ? `This ${label} has expired.` : `Expires in ${timeLeftLabel}. It works once.`}
        </p>
    </div>

    <div class="flex gap-2">
        <button
            type="button"
            onclick={copyCode}
            disabled={expired}
            class="flex flex-1 items-center justify-center gap-2 rounded-md bg-[var(--color-accent)] px-4 py-2.5 text-sm font-semibold text-white transition hover:opacity-90 disabled:opacity-50"
        >
            <Icon icon={copied ? 'mdi:check' : 'mdi:content-copy'} class="text-base" />
            {copied ? 'Copied' : `Copy ${label}`}
        </button>
        <button
            type="button"
            onclick={onRenew}
            disabled={renewing}
            class="flex items-center justify-center gap-2 rounded-md border border-[var(--color-line)] px-4 py-2.5 text-sm font-medium text-[var(--color-ink)] transition hover:bg-[var(--color-surface-sunken)] disabled:opacity-50"
        >
            <Icon icon={renewing ? 'mdi:loading' : 'mdi:refresh'} class="text-base {renewing ? 'animate-spin' : ''}" />
            New {label}
        </button>
    </div>
</div>
