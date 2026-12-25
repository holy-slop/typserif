export type ApiKey = {
    id: string;
    name: string;
    key_prefix: string;
    created_at: string;
    last_used_at: string | null;
    rate_limit: number;
    scopes: string;
    expires_at: string | null;
    custom_rate_limit: number | null;
    include_shared: number;
    limited_items: number;
};

export type CreatedApiKey = {
    id: string;
    name: string;
    key: string;
    prefix: string;
    created_at: string;
    scopes: string;
    expires_at: string | null;
    rate_limit: number;
    custom_rate_limit: number | null;
    include_shared: number;
    limited_items: number;
};

export type KeyItemKind = 'document' | 'project' | 'folder';

export type KeyItemChoice = { kind: KeyItemKind; id: string; title: string };

export const KEY_ITEM_ICONS: Record<KeyItemKind, string> = {
    document: 'mdi:file-document-outline',
    project: 'mdi:folder-file-outline',
    folder: 'mdi:folder-outline'
};

export type NewKeyRequest = {
    name: string;
    scopes: string[];
    expires_in_days: number | null;
    rate_limit: number | null;
    include_shared: boolean;
    items: { kind: KeyItemKind; id: string }[] | null;
};

export type OwnLimits = {
    api_enabled: boolean;
    rate_limit: number;
    max_keys: number;
    daily_quota: number;
    key_count: number;
    requests_today: number;
    scopes: string[];
    allow_shared: boolean;
};

export type ConnectCode = { code: string; expires_in_seconds: number };

async function sendKeyRequest<Answer>(address: string, request: NewKeyRequest, fallback: string): Promise<Answer> {
    const response = await fetch(address, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(request) });
    if (!response.ok) throw new Error((await response.text()) || fallback);
    return response.json();
}

export function createKey(request: NewKeyRequest): Promise<CreatedApiKey> {
    return sendKeyRequest('/api/keys', request, 'The key could not be created.');
}

export function createConnectCode(request: NewKeyRequest): Promise<ConnectCode> {
    return sendKeyRequest('/api/keys/connect-codes', request, 'The code could not be created.');
}

export async function fetchOwnLimits(): Promise<OwnLimits> {
    const response = await fetch('/api/keys/limits');
    if (!response.ok) throw new Error('Your API limits could not be loaded.');
    return response.json();
}

export const API_SCOPES = [
    { id: 'render', label: 'Render', icon: 'mdi:file-image-outline', description: 'Turn documents and Typst or LaTeX code into PDFs and images.' },
    { id: 'read', label: 'Read', icon: 'mdi:eye-outline', description: 'Find and read your documents, projects and files.' },
    { id: 'review', label: 'Review', icon: 'mdi:comment-text-outline', description: 'Read and add comments and suggestions.' },
    { id: 'edit', label: 'Edit', icon: 'mdi:pencil-outline', description: 'Create and change documents and projects, upload files, and accept suggestions.' },
    { id: 'git', label: 'Git', icon: 'mdi:source-branch', description: 'Import repositories, and pull and push linked projects.' }
];

export const EXPIRY_CHOICES = [
    { days: 0, label: 'Never' },
    { days: 7, label: 'In 7 days' },
    { days: 30, label: 'In 30 days' },
    { days: 90, label: 'In 90 days' },
    { days: 365, label: 'In 1 year' }
];

export function keyFromCreated(created: CreatedApiKey): ApiKey {
    return {
        id: created.id,
        name: created.name,
        key_prefix: created.prefix,
        created_at: created.created_at,
        last_used_at: null,
        rate_limit: created.rate_limit,
        scopes: created.scopes,
        expires_at: created.expires_at,
        custom_rate_limit: created.custom_rate_limit,
        include_shared: created.include_shared,
        limited_items: created.limited_items
    };
}

export function scopeLabels(scopes: string): string[] {
    return scopes
        .split(',')
        .map((scope) => API_SCOPES.find((known) => known.id === scope.trim())?.label ?? scope.trim())
        .filter(Boolean);
}

export function isExpired(expiresAt: string | null): boolean {
    if (!expiresAt) return false;
    return new Date(expiresAt.replace(' ', 'T') + 'Z').getTime() <= Date.now();
}
