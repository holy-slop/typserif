export type PermissionName = 'allow_review' | 'allow_edits' | 'allow_git' | 'allow_shared';

export type PermissionChoice = 'default' | 'on' | 'off';

export type PermissionOverrides = Record<PermissionName, boolean | null>;

export type PermissionDraft = Record<PermissionName, PermissionChoice>;

export const PERMISSION_FIELDS: { name: PermissionName; label: string }[] = [
    { name: 'allow_review', label: 'Comments and suggestions' },
    { name: 'allow_edits', label: 'Editing' },
    { name: 'allow_git', label: 'Git' },
    { name: 'allow_shared', label: 'Shared items' }
];

function choiceFrom(value: boolean | null): PermissionChoice {
    if (value === null) return 'default';
    return value ? 'on' : 'off';
}

function overrideFrom(choice: PermissionChoice): boolean | null {
    return choice === 'default' ? null : choice === 'on';
}

export function permissionDraft(overrides: PermissionOverrides): PermissionDraft {
    return {
        allow_review: choiceFrom(overrides.allow_review),
        allow_edits: choiceFrom(overrides.allow_edits),
        allow_git: choiceFrom(overrides.allow_git),
        allow_shared: choiceFrom(overrides.allow_shared)
    };
}

export function permissionOverrides(draft: PermissionDraft): PermissionOverrides {
    return {
        allow_review: overrideFrom(draft.allow_review),
        allow_edits: overrideFrom(draft.allow_edits),
        allow_git: overrideFrom(draft.allow_git),
        allow_shared: overrideFrom(draft.allow_shared)
    };
}

export const NO_PERMISSION_OVERRIDES: PermissionOverrides = { allow_review: null, allow_edits: null, allow_git: null, allow_shared: null };
