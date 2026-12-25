<script lang="ts">
    import { inputClass } from '#lib/ts/ui/settings';
    import { PERMISSION_FIELDS, type PermissionDraft } from '#lib/ts/site/api-overrides';

    let { userId, choices = $bindable() }: { userId: string; choices: PermissionDraft } = $props();
</script>

<div class="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-4">
    {#each PERMISSION_FIELDS as field (field.name)}
        <div>
            <label for="{field.name}-{userId}" class="block text-xs font-medium text-[var(--color-ink-muted)]">{field.label}</label>
            <select id="{field.name}-{userId}" bind:value={choices[field.name]} class="{inputClass} mt-1 !max-w-none">
                <option value="default">Default</option>
                <option value="on">On</option>
                <option value="off">Off</option>
            </select>
        </div>
    {/each}
</div>
