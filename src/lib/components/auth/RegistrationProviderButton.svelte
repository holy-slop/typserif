<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { providerIcon, type RegistrationProvider } from '#lib/ts/account/auth-options';

    let { provider }: { provider: RegistrationProvider } = $props();
</script>

<div class="space-y-2">
    <a
        href={provider.registration_url}
        rel="noopener noreferrer"
        class="group w-full flex justify-center items-center gap-2 py-3 px-4 text-sm font-bold rounded-md text-white bg-[var(--color-accent)] hover:opacity-90 focus:outline-none transition"
    >
        <Icon icon={providerIcon(provider)} class="text-lg" />
        Create an account with {provider.name}
        <Icon icon="mdi:arrow-right" class="text-lg group-hover:translate-x-1 transition-transform" />
    </a>
    <p class="text-xs text-center text-[var(--color-ink-muted)]">
        Once your {provider.name} account is ready, come back and continue with {provider.name}.
    </p>
</div>
