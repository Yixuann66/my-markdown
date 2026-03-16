<script>
  import { onMount } from 'svelte'
  import { marked } from 'marked'

  export let content = ''
  let renderedContent = ''
  let previewContainer
  let isReady = false

  // Configure marked
  onMount(() => {
    marked.setOptions({
      breaks: true,
      gfm: true,
      highlight: function(code, lang) {
        // Syntax highlighting would be integrated here with highlight.js
        return code
      }
    })

    // Set up markdown link handling
    if (previewContainer) {
      previewContainer.addEventListener('click', handleLinkClick)
    }

    // Initial render
    isReady = true
    updatePreview()

    return () => {
      if (previewContainer) {
        previewContainer.removeEventListener('click', handleLinkClick)
      }
    }
  })

  function handleLinkClick(e) {
    if (e.target.tagName === 'A' && e.target.href) {
      e.preventDefault()
      // Could open in external browser or handle internally
    }
  }

  async function updatePreview() {
    try {
      renderedContent = await marked.parse(content || '')
    } catch (error) {
      console.error('Failed to parse markdown:', error)
      renderedContent = `<p>Failed to render preview: ${error.message}</p>`
    }
  }

  // Reactive: update preview when content changes
  $: if (isReady) {
    content
    updatePreview()
  }
</script>

<div class="markdown-preview" bind:this={previewContainer}>
  {@html renderedContent}
</div>

<style>
  .markdown-preview {
    width: 100%;
    height: 100%;
    overflow: auto;
    line-height: 1.6;
    color: var(--text-primary);
  }

  .markdown-preview :global(h1) {
    font-size: 2em;
    font-weight: 600;
    margin: 0.67em 0;
    padding-bottom: 0.3em;
    border-bottom: 1px solid var(--border-color);
  }

  .markdown-preview :global(h2) {
    font-size: 1.5em;
    font-weight: 600;
    margin: 0.83em 0;
    padding-bottom: 0.3em;
    border-bottom: 1px solid var(--border-color);
  }

  .markdown-preview :global(h3) {
    font-size: 1.25em;
    font-weight: 600;
    margin: 1em 0;
  }

  .markdown-preview :global(h4) {
    font-size: 1em;
    font-weight: 600;
    margin: 1.33em 0;
  }

  .markdown-preview :global(p) {
    margin: 1em 0;
  }

  .markdown-preview :global(code) {
    background: var(--code-bg);
    padding: 0.2em 0.4em;
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 0.9em;
  }

  .markdown-preview :global(pre) {
    background: var(--code-bg);
    padding: 1rem;
    border-radius: 6px;
    overflow-x: auto;
    margin: 1em 0;
  }

  .markdown-preview :global(pre code) {
    background: transparent;
    padding: 0;
  }

  .markdown-preview :global(blockquote) {
    border-left: 4px solid var(--border-light);
    padding-left: 1rem;
    margin: 1em 0;
    color: var(--text-secondary);
  }

  .markdown-preview :global(ul), .markdown-preview :global(ol) {
    margin: 1em 0;
    padding-left: 2rem;
  }

  .markdown-preview :global(li) {
    margin: 0.5em 0;
  }

  .markdown-preview :global(a) {
    color: var(--accent-color);
    text-decoration: none;
  }

  .markdown-preview :global(a:hover) {
    text-decoration: underline;
  }

  .markdown-preview :global(table) {
    border-collapse: collapse;
    width: 100%;
    margin: 1em 0;
  }

  .markdown-preview :global(th), .markdown-preview :global(td) {
    border: 1px solid var(--border-color);
    padding: 0.5em 1em;
    text-align: left;
  }

  .markdown-preview :global(th) {
    background: var(--bg-tertiary);
  }

  .markdown-preview :global(tr:nth-child(even)) {
    background: var(--bg-secondary);
  }

  .markdown-preview :global(img) {
    max-width: 100%;
    height: auto;
  }

  .markdown-preview :global(hr) {
    border: none;
    border-top: 1px solid var(--border-color);
    margin: 2em 0;
  }
</style>
