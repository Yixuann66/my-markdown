<script>
  import { createEventDispatcher } from 'svelte'

  export let showPreview = true
  export let title = ''
  export let saveStatus = 'saved'  // 'saved' | 'saving' | 'unsaved'

  const dispatch = createEventDispatcher()

  function togglePreview() {
    dispatch('togglePreview')
  }

  function insertMarkdown(before, after) {
    dispatch('insert', { before, after })
  }

  function handleTitleInput(event) {
    dispatch('titleChange', { title: event.target.value })
  }

  function handleSave() {
    dispatch('save')
  }

  function handleImport() {
    dispatch('import')
  }

  function handleExport() {
    dispatch('export')
  }
</script>

<div class="toolbar">
  <input
    type="text"
    class="title-input"
    placeholder="Note title..."
    bind:value={title}
    on:input={handleTitleInput}
  />

  <!-- Save status indicator -->
  <div class="save-status">
    {#if saveStatus === 'saving'}
      <span class="saving">Saving...</span>
    {:else if saveStatus === 'unsaved'}
      <span class="unsaved">●</span>
    {:else}
      <span class="saved">✓</span>
    {/if}
  </div>

  <div class="toolbar-actions">
    <button
      class="toolbar-btn save-btn"
      on:click={handleSave}
      title="Save (Cmd/Ctrl+S)"
      disabled={saveStatus === 'saving'}
    >
      Save
    </button>

    <button
      class="toolbar-btn"
      on:click={handleImport}
      title="Import Markdown File"
    >
      Import
    </button>

    <button
      class="toolbar-btn"
      on:click={handleExport}
      title="Export as Markdown File"
    >
      Export
    </button>

    <button
      class="toolbar-btn"
      on:click={togglePreview}
      title="Toggle Preview"
    >
      {showPreview ? 'Hide Preview' : 'Show Preview'}
    </button>

    <button
      class="toolbar-btn"
      title="Bold"
      on:click={() => insertMarkdown('**', '**')}
    >
      <strong>B</strong>
    </button>

    <button
      class="toolbar-btn"
      title="Italic"
      on:click={() => insertMarkdown('*', '*')}
    >
      <em>I</em>
    </button>

    <button
      class="toolbar-btn"
      title="Code"
      on:click={() => insertMarkdown('`', '`')}
    >
      &lt;/&gt;
    </button>

    <button
      class="toolbar-btn"
      title="Heading"
      on:click={() => insertMarkdown('## ', '')}
    >
      H
    </button>

    <button
      class="toolbar-btn"
      title="Link"
      on:click={() => insertMarkdown('[', '](url)')}
    >
      🔗
    </button>
  </div>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-color);
  }

  .title-input {
    flex: 1;
    padding: 0.5rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 1rem;
    font-weight: 600;
  }

  .title-input:focus {
    outline: none;
    border-color: var(--accent-color);
  }

  .save-status {
    padding: 0.4rem 0.75rem;
    min-width: 60px;
    text-align: center;
    margin-left: 0.5rem;
    font-size: 12px;
  }

  .save-status .saving {
    color: var(--accent-color);
  }

  .save-status .unsaved {
    color: var(--warning-color);
    font-size: 16px;
  }

  .save-status .saved {
    color: var(--success-color);
  }

  .toolbar-actions {
    display: flex;
    gap: 0.5rem;
    margin-left: 1rem;
  }

  .toolbar-btn {
    padding: 0.4rem 0.75rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    cursor: pointer;
    font-size: 13px;
    transition: background 0.2s;
  }

  .toolbar-btn:hover {
    background: var(--bg-hover);
  }

  .toolbar-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .save-btn {
    background: var(--accent-color);
    border-color: var(--accent-color);
    color: #fff;
  }

  .save-btn:hover:not(:disabled) {
    background: var(--accent-hover);
  }
</style>
