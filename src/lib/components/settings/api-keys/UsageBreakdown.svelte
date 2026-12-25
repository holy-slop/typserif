<script lang="ts">
    import { averageTime, type UsageCounts } from '#lib/ts/account/api-usage';

    type Row = UsageCounts & { id: string; name: string };

    let { title, rows, isCode = false }: { title: string; rows: Row[]; isCode?: boolean } = $props();
</script>

<div class="overflow-x-auto">
    <table class="w-full text-left text-xs">
        <thead class="text-[var(--color-ink-muted)]">
            <tr>
                <th scope="col" class="py-1.5 pr-3 font-medium">{title}</th>
                <th scope="col" class="px-3 py-1.5 text-right font-medium">Requests</th>
                <th scope="col" class="px-3 py-1.5 text-right font-medium">Failed</th>
                <th scope="col" class="px-3 py-1.5 text-right font-medium">Refused</th>
                <th scope="col" class="py-1.5 pl-3 text-right font-medium">Average time</th>
            </tr>
        </thead>
        <tbody class="text-[var(--color-ink)] tabular-nums">
            {#each rows as row (row.id)}
                <tr class="border-t border-[var(--color-line)]">
                    <td class="max-w-64 truncate py-1.5 pr-3 {isCode ? 'font-mono' : ''}" title={row.name}>{row.name}</td>
                    <td class="px-3 py-1.5 text-right">{row.count.toLocaleString()}</td>
                    <td class="px-3 py-1.5 text-right">{row.failed.toLocaleString()}</td>
                    <td class="px-3 py-1.5 text-right">{row.rejected.toLocaleString()}</td>
                    <td class="py-1.5 pl-3 text-right">{averageTime(row)}</td>
                </tr>
            {/each}
        </tbody>
    </table>
</div>
