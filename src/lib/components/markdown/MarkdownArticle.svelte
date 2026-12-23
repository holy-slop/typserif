<script lang="ts">
	let { html, zoom = 1 }: { html: string; zoom?: number } = $props();
</script>

<article class="markdown-body" style="--markdown-zoom: {zoom};">{@html html}</article>

<style>
	.markdown-body {
		color: var(--color-ink);
		font-size: calc(0.95rem * var(--markdown-zoom, 1));
		line-height: 1.65;
		overflow-wrap: break-word;
	}
	.markdown-body :global(h1),
	.markdown-body :global(h2),
	.markdown-body :global(h3),
	.markdown-body :global(h4),
	.markdown-body :global(h5),
	.markdown-body :global(h6) {
		font-weight: 700;
		line-height: 1.25;
		margin: 1.5em 0 0.6em;
	}
	.markdown-body :global(h1) {
		font-size: 1.9em;
		padding-bottom: 0.3em;
		border-bottom: 1px solid var(--color-line);
	}
	.markdown-body :global(h2) {
		font-size: 1.45em;
		padding-bottom: 0.3em;
		border-bottom: 1px solid var(--color-line);
	}
	.markdown-body :global(h3) {
		font-size: 1.2em;
	}
	.markdown-body :global(> :first-child) {
		margin-top: 0;
	}
	.markdown-body :global(p),
	.markdown-body :global(ul),
	.markdown-body :global(ol),
	.markdown-body :global(blockquote),
	.markdown-body :global(pre),
	.markdown-body :global(table) {
		margin: 0 0 1em;
	}
	.markdown-body :global(ul) {
		list-style: disc;
		padding-left: 1.6em;
	}
	.markdown-body :global(ol) {
		list-style: decimal;
		padding-left: 1.6em;
	}
	.markdown-body :global(li + li) {
		margin-top: 0.25em;
	}
	.markdown-body :global(a) {
		color: var(--color-accent);
		text-decoration: underline;
	}
	.markdown-body :global(blockquote) {
		border-left: 3px solid var(--color-line);
		padding-left: 1em;
		color: var(--color-ink-muted);
	}
	.markdown-body :global(code) {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 0.875em;
		background: var(--color-surface-sunken);
		border-radius: 4px;
		padding: 0.15em 0.35em;
	}
	.markdown-body :global(pre) {
		background: var(--color-surface-sunken);
		border-radius: 6px;
		padding: 0.9em 1em;
		overflow-x: auto;
	}
	.markdown-body :global(pre code) {
		background: none;
		padding: 0;
	}
	.markdown-body :global(table) {
		border-collapse: collapse;
		display: block;
		overflow-x: auto;
	}
	.markdown-body :global(th),
	.markdown-body :global(td) {
		border: 1px solid var(--color-line);
		padding: 0.4em 0.75em;
	}
	.markdown-body :global(th) {
		background: var(--color-surface-muted);
		font-weight: 600;
	}
	.markdown-body :global(hr) {
		border: 0;
		border-top: 1px solid var(--color-line);
		margin: 1.5em 0;
	}
	.markdown-body :global(img) {
		max-width: 100%;
	}
</style>
