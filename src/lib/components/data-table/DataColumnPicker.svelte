<script lang="ts">
	import type { BestValue } from '#lib/ts/data-table/best-values';

	let { rows, hasHeader, columns = $bindable(), best = $bindable() }: {
		rows: string[][];
		hasHeader: boolean;
		columns: number[];
		best: Map<number, BestValue>;
	} = $props();

	const SHOWN_ROWS = 6;

	let shownRows = $derived((hasHeader ? rows.slice(1) : rows).slice(0, SHOWN_ROWS));

	function columnName(column: number) {
		return (hasHeader && rows[0][column]) || `Column ${column + 1}`;
	}

	function toggleColumn(column: number) {
		columns = columns.includes(column) ? columns.filter((other) => other !== column) : [...columns, column].sort((first, second) => first - second);
	}

	function chooseBest(column: number, choice: string) {
		const next = new Map(best);
		if (choice === 'highest' || choice === 'lowest') next.set(column, choice);
		else next.delete(column);
		best = next;
	}
</script>

<div class="max-h-80 overflow-auto rounded-md border border-[var(--color-line)]">
	<table class="w-full border-collapse text-xs">
		<thead class="sticky top-0 bg-[var(--color-surface-muted)]">
			<tr>
				{#each rows[0] as _, column (column)}
					<th class="border-b border-r border-[var(--color-line)] p-2 text-left align-top font-normal last:border-r-0">
						<label class="flex items-center gap-1.5 font-semibold text-[var(--color-ink)]">
							<input type="checkbox" checked={columns.includes(column)} onchange={() => toggleColumn(column)} />
							<span class="max-w-40 truncate" title={columnName(column)}>{columnName(column)}</span>
						</label>
						<select
							value={best.get(column) ?? 'none'}
							disabled={!columns.includes(column)}
							onchange={(event) => chooseBest(column, event.currentTarget.value)}
							aria-label={`Bold value in ${columnName(column)}`}
							class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] py-1.5 pl-2 pr-7 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none mt-1.5 min-w-28 disabled:opacity-50"
						>
							<option value="none">No bold</option>
							<option value="highest">Bold highest</option>
							<option value="lowest">Bold lowest</option>
						</select>
					</th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each shownRows as row, index (index)}
				<tr>
					{#each row as cell, column (column)}
						<td class="max-w-48 truncate border-r border-t border-[var(--color-line)] px-2 py-1.5 last:border-r-0 {columns.includes(column) ? 'text-[var(--color-ink)]' : 'text-[var(--color-ink-muted)] opacity-40'}">{cell}</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>
