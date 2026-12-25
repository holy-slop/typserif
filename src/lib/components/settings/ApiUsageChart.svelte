<script lang="ts">
    import { Chart, BarController, BarElement, CategoryScale, LinearScale, Legend, Tooltip } from 'chart.js';
    import type { UsageBar } from '#lib/ts/account/api-usage';

    Chart.register(BarController, BarElement, CategoryScale, LinearScale, Legend, Tooltip);

    let { bars }: { bars: UsageBar[] } = $props();

    const LIGHT_COLORS = { successful: '#1e66f5', unsuccessful: '#d20f39' };
    const DARK_COLORS = { successful: '#3987e5', unsuccessful: '#e66767' };

    let canvas = $state<HTMLCanvasElement | null>(null);

    function cssColor(name: string, fallback: string) {
        return getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;
    }

    $effect(() => {
        if (!canvas) return;
        const colors = document.documentElement.dataset.theme === 'dark' ? DARK_COLORS : LIGHT_COLORS;
        const muted = cssColor('--color-ink-muted', '#6c6f85');
        const surface = cssColor('--color-surface', '#ffffff');
        const barStyle = { stack: 'requests', borderColor: surface, borderWidth: { top: 2 }, borderRadius: 4, maxBarThickness: 24 };
        const chart = new Chart(canvas, {
            type: 'bar',
            data: {
                labels: bars.map((bar) => bar.label),
                datasets: [
                    { ...barStyle, label: 'Successful', data: bars.map((bar) => bar.successful), backgroundColor: colors.successful },
                    { ...barStyle, label: 'Failed or refused', data: bars.map((bar) => bar.unsuccessful), backgroundColor: colors.unsuccessful }
                ]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                animation: false,
                interaction: { mode: 'index', intersect: false },
                plugins: { legend: { position: 'bottom', labels: { color: muted, boxWidth: 10, boxHeight: 10, font: { size: 11 } } } },
                scales: {
                    y: { stacked: true, beginAtZero: true, ticks: { precision: 0, color: muted, font: { size: 10 } }, grid: { color: `${muted}22` } },
                    x: { stacked: true, ticks: { color: muted, font: { size: 10 }, maxTicksLimit: 10, maxRotation: 0 }, grid: { display: false } }
                }
            }
        });
        return () => chart.destroy();
    });
</script>

<div class="h-52">
    <canvas bind:this={canvas} aria-label="Successful and unsuccessful API requests over time"></canvas>
</div>
