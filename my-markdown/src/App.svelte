<script>
  import { onMount } from 'svelte'
  import Editor from './routes/editor/Editor.svelte'
  import Settings from './routes/settings/Settings.svelte'
  import { theme } from './lib/stores/theme.js'

  let currentPage = 'editor'  // 'editor' | 'settings'

  let currentNote = {
    id: null,
    title: 'Untitled',
    content: '# Welcome to My Markdown\n\nThis is your new markdown document.\n\n## Features\n\n- Live preview\n- AI assistance\n- Note management\n- Local storage\n\nStart typing...'
  }

  let notes = []

  function navigateTo(page) {
    currentPage = page
  }

  onMount(async () => {
    // Initialize theme
    theme.init()

    // Load notes on startup
    try {
      const { invoke } = await import('@tauri-apps/api/core')
      notes = await invoke('get_notes')
      if (notes.length > 0) {
        currentNote = notes[0]
      }
    } catch (error) {
      console.error('Failed to load notes:', error)
    }
  })
</script>

<div class="app-container">
  {#if currentPage === 'editor'}
    <Editor {currentNote} bind:notes on:navigateSettings={() => currentPage = 'settings'} />
  {/if}

  {#if currentPage === 'settings'}
    <Settings on:back={() => currentPage = 'editor'} />
  {/if}
</div>

<style>
  .app-container {
    width: 100%;
    height: 100vh;
    display: flex;
  }
</style>
