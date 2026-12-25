export type UsagePeriod = '1hr' | '1day' | '1week' | '1month';

export type UsageCounts = { count: number; failed: number; rejected: number; total_ms: number };

export type UsagePoint = UsageCounts & { date: string };

export type KeyUsage = UsageCounts & { id: string; name: string };

export type EndpointUsage = UsageCounts & { endpoint: string };

export type UsageReport = { points: UsagePoint[]; keys: KeyUsage[]; endpoints: EndpointUsage[] | null };

export type UsageBar = { label: string; successful: number; unsuccessful: number };

export const USAGE_PERIODS: { value: UsagePeriod; label: string; title: string }[] = [
    { value: '1hr', label: '1H', title: 'Last 60 minutes' },
    { value: '1day', label: '24H', title: 'Last 24 hours' },
    { value: '1week', label: '7D', title: 'Last 7 days' },
    { value: '1month', label: '30D', title: 'Last 30 days' }
];

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;

const MINUTE_KEY_LENGTH = 16;
const HOUR_KEY_LENGTH = 13;
const DAY_KEY_LENGTH = 10;

const PERIOD_BARS: Record<UsagePeriod, { bars: number; stepMs: number; keyLength: number }> = {
    '1hr': { bars: 60, stepMs: MINUTE_MS, keyLength: MINUTE_KEY_LENGTH },
    '1day': { bars: 24, stepMs: HOUR_MS, keyLength: HOUR_KEY_LENGTH },
    '1week': { bars: 7, stepMs: DAY_MS, keyLength: DAY_KEY_LENGTH },
    '1month': { bars: 30, stepMs: DAY_MS, keyLength: DAY_KEY_LENGTH }
};

function barLabel(key: string) {
    if (key.length === DAY_KEY_LENGTH) return key.slice(5);
    const time = key.slice(11);
    return key.length === HOUR_KEY_LENGTH ? `${time}:00` : time;
}

export function usageBars(points: UsagePoint[], period: UsagePeriod, now: Date): UsageBar[] {
    const { bars, stepMs, keyLength } = PERIOD_BARS[period];
    const pointsByDate = new Map(points.map((point) => [point.date, point]));
    return Array.from({ length: bars }, (_, index) => {
        const time = new Date(now.getTime() - (bars - 1 - index) * stepMs);
        const key = time.toISOString().replace('T', ' ').slice(0, keyLength);
        const point = pointsByDate.get(key);
        return {
            label: barLabel(key),
            successful: point ? Math.max(0, point.count - point.failed) : 0,
            unsuccessful: point ? point.failed + point.rejected : 0
        };
    });
}

export function sumUsage(rows: UsageCounts[]): UsageCounts {
    const total = { count: 0, failed: 0, rejected: 0, total_ms: 0 };
    for (const row of rows) {
        total.count += row.count;
        total.failed += row.failed;
        total.rejected += row.rejected;
        total.total_ms += row.total_ms;
    }
    return total;
}

export function averageTime(usage: UsageCounts): string {
    if (usage.count === 0) return '-';
    const milliseconds = usage.total_ms / usage.count;
    return milliseconds < 1000 ? `${Math.round(milliseconds)} ms` : `${(milliseconds / 1000).toFixed(1)} s`;
}

export function failureRate(usage: UsageCounts): string {
    if (usage.count === 0) return 'no requests';
    const percent = (Math.min(usage.failed, usage.count) / usage.count) * 100;
    return `${percent > 0 && percent < 1 ? 'under 1' : Math.round(percent)}% of requests`;
}

export async function fetchUsage(period: UsagePeriod, keyId: string): Promise<UsageReport> {
    const params = new URLSearchParams({ period });
    if (keyId) params.set('key_id', keyId);
    const response = await fetch(`/api/keys/usage?${params}`);
    if (!response.ok) throw new Error('Your API usage could not be loaded.');
    return response.json();
}
