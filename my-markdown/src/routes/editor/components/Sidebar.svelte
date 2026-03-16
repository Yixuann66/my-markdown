<script>
  import { createEventDispatcher } from 'svelte'

  export let notes = []
  export let currentNote = null
  export let onSelect = null
  export let onNew = null
  export let searchQuery = ''
  export let width = 280

  const dispatch = createEventDispatcher()
  let showSearch = false

  function handleSelect(note) {
    if (onSelect) onSelect(note)
  }

  function handleNew() {
    if (onNew) onNew()
  }

  function handleSettings() {
    dispatch('navigateSettings')
  }

  function handleDelete(noteId, event) {
    event.stopPropagation()
    dispatch('delete', noteId)
  }

  $: filteredNotes = searchQuery
    ? notes.filter(n =>
        n.title?.toLowerCase().includes(searchQuery.toLowerCase()) ||
        n.content?.toLowerCase().includes(searchQuery.toLowerCase())
      )
    : notes

  $: formattedNotes = filteredNotes.map(n => ({
    ...n,
    preview: n.content?.substring(0, 100) || '',
    date: new Date(n.updated_at).toLocaleDateString()
  }))
</script>

<div class="sidebar">
  <div class="sidebar-header">
    <button class="new-btn" on:click={handleNew}>+ New</button>
    <button class="search-btn" on:click={() => showSearch = !showSearch}>
      {showSearch ? '×' : '🔍'}
    </button>
    <button class="settings-btn" on:click={handleSettings} title="Settings">
      ⚙️
    </button>
  </div>

  {#if showSearch}
    <div class="search-container">
      <input
        type="text"
        placeholder="Search notes..."
        bind:value={searchQuery}
        class="search-input"
      />
    </div>
  {/if}

  <div class="notes-list">
    {#each formattedNotes as note (note.id || 'new')}
      <div
        class="note-item {note.id === currentNote?.id ? 'active' : ''}"
        on:click={() => handleSelect(note)}
      >
        <div class="note-title">{note.title || 'Untitled'}</div>
        <div class="note-preview">{note.preview}</div>
        <div class="note-meta">
          <span class="note-date">{note.date}</span>
          <button
            class="delete-btn"
            on:click={(e) => handleDelete(note.id, e)}
            aria-label="Delete note"
          >🗑️</button>
        </div>
      </div>
    {/each}

    {#if formattedNotes.length === 0}
      <div class="empty-state">
        <p>No notes found</p>
      </div>
    {/if}
  </div>
</div>

<style>
  .sidebar {
    width: 300px;
    background: var(--bg-secondary);
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border-color);
  }

  .sidebar-header {
    display: flex;
    gap: 0.5rem;
    padding: 1rem;
    border-bottom: 1px solid var(--border-color);
  }

  .new-btn, .search-btn, .settings-btn {
    flex: 1;
    padding: 0.5rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    color: var(--text-primary);
    border-radius: 4px;
    cursor: pointer;
    font-size: 14px;
    transition: background 0.2s;
  }

  .new-btn:hover, .search-btn:hover, .settings-btn:hover {
    background: var(--bg-hover);
  }

  .settings-btn {
    font-size: 16px;
  }

  .search-container {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border-color);
  }

  .search-input {
    width: 100%;
    padding: 0.5rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 14px;
  }

  .search-input:focus {
    outline: none;
    border-color: var(--accent-color);
  }

  .notes-list {
    flex: 1;
    overflow-y: auto;
  }

  .note-item {
    padding: 1rem;
    border-bottom: 1px solid var(--border-color);
    cursor: pointer;
    transition: background 0.2s;
  }

  .note-item:hover {
    background: var(--bg-tertiary);
  }

  .note-item.active {
    background: var(--bg-tertiary);
    border-left: 3px solid var(--accent-color);
  }

  .note-title {
    font-weight: 600;
    margin-bottom: 0.25rem;
    color: var(--text-primary);
  }

  .note-preview {
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-bottom: 0.5rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 0.75rem;
    color: var(--text-muted);
  }

  .note-date {
    font-size: 0.75rem;
    color: var(--text-muted);
  }

  .delete-btn {
    background: none;
    border: none;
    cursor: pointer;
    padding: 0.25rem 0.5rem;
    font-size: 14px;
    opacity: 0.5;
    transition: opacity 0.2s;
  }

  .delete-btn:hover {
    opacity: 1;
  }

  .empty-state {
    padding: 2rem;
    text-align: center;
    color: var(--text-muted);
  }
</style>
