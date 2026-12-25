import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { averageTime, failureRate, sumUsage, usageBars, type UsagePoint } from './api-usage';

const now = new Date('2026-12-19T10:30:15Z');

function point(date: string, count: number, failed = 0, rejected = 0): UsagePoint {
    return { date, count, failed, rejected, total_ms: count * 20 };
}

describe('usageBars', () => {
    test('fills every bar of a period and ends now', () => {
        assert.equal(usageBars([], '1hr', now).length, 60);
        assert.equal(usageBars([], '1month', now).length, 30);
        assert.equal(usageBars([], '1day', now).at(-1)?.label, '10:00');
        assert.equal(usageBars([], '1week', now)[0].label, '12-13');
    });

    test('splits requests into successful and unsuccessful', () => {
        const bars = usageBars([point('2026-12-19', 10, 2, 3)], '1week', now);
        assert.deepEqual(bars.at(-1), { label: '12-19', successful: 8, unsuccessful: 5 });
    });

    test('places minutes and hours', () => {
        assert.equal(usageBars([point('2026-12-19 10:30', 4)], '1hr', now).at(-1)?.successful, 4);
        assert.equal(usageBars([point('2026-12-19 09', 6)], '1day', now).at(-2)?.successful, 6);
    });
});

describe('usage numbers', () => {
    test('adds up rows', () => {
        assert.deepEqual(sumUsage([point('a', 2, 1), point('b', 3, 0, 4)]), { count: 5, failed: 1, rejected: 4, total_ms: 100 });
    });

    test('formats averages and rates', () => {
        assert.equal(averageTime({ count: 2, failed: 0, rejected: 0, total_ms: 3000 }), '1.5 s');
        assert.equal(averageTime({ count: 0, failed: 0, rejected: 2, total_ms: 0 }), '-');
        assert.equal(failureRate({ count: 1000, failed: 1, rejected: 0, total_ms: 0 }), 'under 1% of requests');
    });
});
