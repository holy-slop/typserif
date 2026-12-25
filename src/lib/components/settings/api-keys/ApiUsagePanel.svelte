<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { averageTime, failureRate, fetchUsage, sumUsage, usageBars, USAGE_PERIODS, type UsagePeriod, type UsageReport } from '#lib/ts/account/api-usage';
    import type { ApiKey } from '#lib/ts/account/api-keys';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import UsageBreakdown from './UsageBreakdown.svelte';

    let { keys }: { keys: ApiKey[] } = $props();

    const usageChart = () => import('#lib/components/settings/ApiUsageChart.svelte');

    let period = $state<UsagePeriod>('1week');
    let keyId = $state('');
    let report = $state<UsageReport | null>(null);
    let loadedPeriod = $state<UsagePeriod>('1week');
    let loadedAt = $state(new Date());
    let error = $state('');
    let latestRequest = 0;

    let total = $derived(sumUsage(report?.points ?? []));
    let bars = $derived(usageBars(report?.points ?? [], loadedPeriod, loadedAt));
    let hasUsage = $derived(total.count + total.rejected > 0);
    let loadedPeriodTitle = $derived(USAGE_PERIODS.find((item) => item.value === loadedPeriod)?.title.toLowerCase());
    let endpointRows = $derived(report?.endpoints?.map((usage) => ({ ...usage, id: usage.endpoint, name: usage.endpoint })) ?? []);
    let selectedKeyId = $derived(keys.some((key) => key.id === keyId) ? keyId : '');

    async function load(selectedPeriod: UsagePeriod, selectedKey: string) {
        const requestNumber = ++latestRequest;
        try {
            const loaded = await fetchUsage(selectedPeriod, selectedKey);
            if (requestNumber !== latestRequest) return;
            report = loaded;
            loadedPeriod = selectedPeriod;
            loadedAt = new Date();
            error = '';
        } catch (loadError) {
            if (requestNumber === latestRequest) error = (loadError as Error).message;
        }
    }

    $effect(() => {
        load(period, selectedKeyId);
    });
</script>

{#snippet stat(label: string, value: string, hint: string)}
    <div class="bg-[var(--color-surface)] px-5 py-4">
        <dt class="text-xs text-[var(--color-ink-muted)]">{label}</dt>
        <dd class="mt-1 text-2xl font-semibold text-[var(--color-ink)]">{value}</dd>
        <dd class="mt-0.5 text-xs text-[var(--color-ink-muted)]">{hint}</dd>
    </div>
{/snippet}

<SettingsCard title="Usage" description="Times are in UTC. Deleting a key also deletes its history.">
    {#snippet actions()}
        {#if keys.length > 1}
            <select bind:value={keyId} aria-label="API key" class="h-8 max-w-56 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 text-xs text-[var(--color-ink)]">
                <option value="">All keys</option>
                {#each keys as key (key.id)}
                    <option value={key.id}>{key.name}</option>
                {/each}
            </select>
        {/if}
        <div class="flex h-8 items-stretch rounded-md border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-0.5 text-xs font-semibold" role="group" aria-label="Usage period">
            {#each USAGE_PERIODS as item (item.value)}
                <button
                    type="button"
                    aria-pressed={period === item.value}
                    title={item.title}
                    onclick={() => (period = item.value)}
                    class="rounded px-2.5 transition {period === item.value
                        ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
                        : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
                >
                    {item.label}
                </button>
            {/each}
        </div>
    {/snippet}

    {#if error}
        <p class="px-5 py-4 text-sm text-[var(--color-danger)]">{error}</p>
    {:else if !report}
        <p class="flex items-center justify-center gap-2 px-5 py-10 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
    {:else if !hasUsage}
        <div class="flex flex-col items-center px-5 py-10 text-center text-[var(--color-ink-muted)]">
            <Icon icon="mdi:chart-bar" class="mb-2 text-3xl opacity-50" />
            <p class="text-sm">No requests in the {loadedPeriodTitle}.</p>
        </div>
    {:else}
        <dl class="grid grid-cols-2 gap-px bg-[var(--color-line)] lg:grid-cols-4">
            {@render stat('Requests', total.count.toLocaleString(), 'accepted')}
            {@render stat('Failed', total.failed.toLocaleString(), failureRate(total))}
            {@render stat('Refused', total.rejected.toLocaleString(), 'by limits, scopes or bad requests')}
            {@render stat('Average time', averageTime(total), 'for each accepted request')}
        </dl>
        <div class="space-y-3 px-5 py-4">
            {#await usageChart() then chart}
                <chart.default {bars} />
            {/await}
            <details class="text-xs text-[var(--color-ink-muted)]">
                <summary class="cursor-pointer">Show as a table</summary>
                <table class="mt-2 w-full text-left tabular-nums">
                    <thead>
                        <tr>
                            <th scope="col" class="py-1 font-medium">Time (UTC)</th>
                            <th scope="col" class="py-1 text-right font-medium">Successful</th>
                            <th scope="col" class="py-1 text-right font-medium">Failed or refused</th>
                        </tr>
                    </thead>
                    <tbody class="text-[var(--color-ink)]">
                        {#each bars.filter((bar) => bar.successful + bar.unsuccessful > 0) as bar (bar.label)}
                            <tr class="border-t border-[var(--color-line)]">
                                <td class="py-1">{bar.label}</td>
                                <td class="py-1 text-right">{bar.successful.toLocaleString()}</td>
                                <td class="py-1 text-right">{bar.unsuccessful.toLocaleString()}</td>
                            </tr>
                        {/each}
                    </tbody>
                </table>
            </details>
        </div>
        {#if report.keys.length > 1}
            <div class="px-5 py-4"><UsageBreakdown title="Key" rows={report.keys} /></div>
        {/if}
        {#if endpointRows.length > 0}
            <div class="px-5 py-4"><UsageBreakdown title="Most used endpoints" rows={endpointRows} isCode /></div>
        {:else if report.endpoints === null}
            <p class="px-5 py-3 text-xs text-[var(--color-ink-muted)]">Choose 7 or 30 days to see the most used endpoints.</p>
        {/if}
    {/if}
</SettingsCard>
