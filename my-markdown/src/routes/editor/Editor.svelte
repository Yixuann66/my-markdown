<script>
  import { createEventDispatcher, onMount } from 'svelte'
  import { open, save } from '@tauri-apps/plugin-dialog'
  import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs'
  import MarkdownEditor from './components/MarkdownEditor.svelte'
  import PreviewPane from './components/PreviewPane.svelte'
  import Sidebar from './components/Sidebar.svelte'
  import Toolbar from './components/Toolbar.svelte'

  export let currentNote
  export let notes = []

  const dispatch = createEventDispatcher()

  // Primary state
  let editorContent = ''
  let noteTitle = 'Untitled'
  let showPreview = true
  let markdownEditor = null
  let previewPaneEl = null

  // Panel sizes
  let sidebarWidth = 280
  let editorWidthPercent = 50

  // Editing state
  let hasUnsavedChanges = false
  let saveTimeout = null
  let saveStatus = 'saved'
  let saveResolve = null

  // Sync scroll state
  let isSyncingScroll = false

  // Toast notification state
  let toast = { show: false, message: '', type: 'success' }
  let toastTimeout = null

  function showToast(message, type = 'success') {
    if (toastTimeout) clearTimeout(toastTimeout)
    toast = { show: true, message, type }
    toastTimeout = setTimeout(() => {
      toast = { ...toast, show: false }
    }, 3000)
  }

  // Initialize state from currentNote
  $: if (currentNote && !hasUnsavedChanges) {
    noteTitle = currentNote.title || 'Untitled'
    editorContent = currentNote.content || ''
  }

  // === Save functions ===
  async function saveNote() {
    if (saveTimeout) clearTimeout(saveTimeout)

    return new Promise((resolve) => {
      saveResolve = resolve
      saveTimeout = setTimeout(async () => {
        try {
          const { invoke } = await import('@tauri-apps/api/core')
          const noteData = {
            id: currentNote.id,
            title: noteTitle || 'Untitled',
            content: editorContent
          }
          const id = await invoke('save_note', { note: noteData })

          const existingIndex = notes.findIndex(n => n.id === currentNote.id)
          if (existingIndex >= 0) {
            notes[existingIndex] = { ...noteData, id }
          } else {
            notes = [{ ...noteData, id }, ...notes]
          }

          currentNote = { ...currentNote, id, title: noteTitle, content: editorContent }
          hasUnsavedChanges = false
          saveStatus = 'saved'
        } catch (error) {
          console.error('Failed to save note:', error)
          saveStatus = 'unsaved'
        }
        if (saveResolve) {
          saveResolve()
          saveResolve = null
        }
      }, 500)
    })
  }

  async function forceSave() {
    if (saveTimeout) clearTimeout(saveTimeout)
    saveStatus = 'saving'
    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const noteData = {
        id: currentNote.id,
        title: noteTitle || 'Untitled',
        content: editorContent
      }
      const id = await invoke('save_note', { note: noteData })

      const existingIndex = notes.findIndex(n => n.id === currentNote.id)
      if (existingIndex >= 0) {
        notes[existingIndex] = { ...noteData, id }
      } else {
        notes = [{ ...noteData, id }, ...notes]
      }

      currentNote = { ...currentNote, id, title: noteTitle, content: editorContent }
      hasUnsavedChanges = false
      saveStatus = 'saved'
    } catch (error) {
      console.error('Failed to save note:', error)
      saveStatus = 'unsaved'
    }
  }

  // === Export Handler ===
  async function handleExport() {
    if (hasUnsavedChanges) {
      await forceSave()
    }

    const filePath = await save({
      defaultPath: `${noteTitle || 'Untitled'}.md`,
      filters: [
        { name: 'Markdown', extensions: ['md'] },
        { name: 'All Files', extensions: ['*'] }
      ]
    })

    if (filePath) {
      try {
        await writeTextFile(filePath, editorContent)
        showToast('导出成功', 'success')
      } catch (error) {
        console.error('Failed to export:', error)
        showToast('导出失败: ' + error.message, 'error')
      }
    }
  }

  // === Import Handler ===
  async function handleImport() {
    if (hasUnsavedChanges) {
      await forceSave()
    }

    const selected = await open({
      multiple: false,
      filters: [
        { name: 'Markdown', extensions: ['md', 'markdown', 'txt'] },
        { name: 'All Files', extensions: ['*'] }
      ]
    })

    if (selected) {
      try {
        const content = await readTextFile(selected)
        // Extract filename for title
        const filename = selected.split(/[/\\]/).pop() || 'imported.md'
        const titleFromFilename = filename.replace(/\.(md|markdown|txt)$/, '')
        // Try to extract title from first H1
        const h1Match = content.match(/^#\s+(.+)$/m)
        const title = h1Match ? h1Match[1].trim() : titleFromFilename

        // Create new note with imported content
        currentNote = {
          id: null,
          title,
          content
        }
        noteTitle = title
        editorContent = content
        hasUnsavedChanges = true
        saveStatus = 'unsaved'

        // Auto-save the new note
        await forceSave()
        showToast('导入成功', 'success')
      } catch (error) {
        console.error('Failed to import:', error)
        showToast('导入失败: ' + error.message, 'error')
      }
    }
  }

  function handleInput(event) {
    editorContent = event.detail.content
    hasUnsavedChanges = true
    saveStatus = 'unsaved'
    saveNote()
  }

  function handleTitleChange(event) {
    noteTitle = event.detail.title
    hasUnsavedChanges = true
    saveStatus = 'unsaved'
    saveNote()
  }

  // Keyboard shortcut
  onMount(() => {
    const handleKeyDown = (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 's') {
        e.preventDefault()
        forceSave()
      }
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  })

  async function selectNote(note) {
    if (note.id === currentNote?.id) return

    if (hasUnsavedChanges && saveTimeout) {
      clearTimeout(saveTimeout)
      try {
        const { invoke } = await import('@tauri-apps/api/core')
        const noteData = {
          id: currentNote.id,
          title: noteTitle || 'Untitled',
          content: editorContent
        }
        await invoke('save_note', { note: noteData })
      } catch (error) {
        console.error('Failed to save note before switch:', error)
      }
    }

    currentNote = note
    noteTitle = note.title || 'Untitled'
    editorContent = note.content || ''
    hasUnsavedChanges = false
    saveStatus = 'saved'
  }

  async function createNewNote() {
    if (hasUnsavedChanges) await saveNote()
    currentNote = { id: null, title: 'Untitled', content: '' }
    hasUnsavedChanges = false
  }

  async function deleteNote(noteId) {
    try {
      const { invoke } = await import('@tauri-apps/api/core')
      await invoke('delete_note', { id: noteId })
      notes = notes.filter(n => n.id !== noteId)

      if (currentNote.id === noteId) {
        currentNote = notes.length > 0 ? notes[0] : { id: null, title: 'Untitled', content: '' }
        hasUnsavedChanges = false
      }
    } catch (error) {
      console.error('Failed to delete note:', error)
    }
  }

  function togglePreview() {
    showPreview = !showPreview
  }

  function handleInsert(before, after) {
    markdownEditor?.insertText?.(before, after)
  }

  // === Sidebar resize ===
  let isResizingSidebar = false

  function startSidebarResize(e) {
    isResizingSidebar = true
    e.preventDefault()
    document.addEventListener('mousemove', doSidebarResize)
    document.addEventListener('mouseup', stopSidebarResize)
  }

  function doSidebarResize(e) {
    if (!isResizingSidebar) return
    // 直接使用鼠标 X 坐标作为侧边栏宽度
    const newWidth = e.clientX
    sidebarWidth = Math.max(200, Math.min(newWidth, 500))
  }

  function stopSidebarResize() {
    isResizingSidebar = false
    document.removeEventListener('mousemove', doSidebarResize)
    document.removeEventListener('mouseup', stopSidebarResize)
  }

  // === Editor/Preview resize ===
  let isResizingEditor = false
  let contentAreaEl = null

  function startEditorResize(e) {
    isResizingEditor = true
    e.preventDefault()
    document.addEventListener('mousemove', doEditorResize)
    document.addEventListener('mouseup', stopEditorResize)
  }

  function doEditorResize(e) {
    if (!isResizingEditor || !contentAreaEl) return
    const rect = contentAreaEl.getBoundingClientRect()
    const percent = ((e.clientX - rect.left) / rect.width) * 100
    editorWidthPercent = Math.max(20, Math.min(percent, 80))
  }

  function stopEditorResize() {
    isResizingEditor = false
    document.removeEventListener('mousemove', doEditorResize)
    document.removeEventListener('mouseup', stopEditorResize)
  }

  // === Sync scroll ===
  function handleEditorScroll(scrollInfo) {
    if (isSyncingScroll || !previewPaneEl || !showPreview) return
    isSyncingScroll = true

    const editorEl = markdownEditor?.getScrollElement?.()
    if (!editorEl) {
      isSyncingScroll = false
      return
    }

    const editorMaxScroll = editorEl.scrollHeight - editorEl.clientHeight
    const previewMaxScroll = previewPaneEl.scrollHeight - previewPaneEl.clientHeight

    if (editorMaxScroll > 0) {
      const ratio = scrollInfo.scrollTop / editorMaxScroll
      previewPaneEl.scrollTop = ratio * previewMaxScroll
    }

    isSyncingScroll = false
  }
</script>

<div class="editor-layout">
  <!-- Sidebar with integrated resize handle -->
  <div class="sidebar-container" style="width: {sidebarWidth}px;">
    <Sidebar
      {notes}
      {currentNote}
      onSelect={selectNote}
      onNew={createNewNote}
      on:delete={(e) => deleteNote(e.detail)}
      on:navigateSettings={() => dispatch('navigateSettings')}
    />
    <!-- Resize handle is part of sidebar, so it moves together -->
    <div class="resize-handle vertical" on:mousedown={startSidebarResize}></div>
  </div>

  <!-- Main content -->
  <div class="main-area">
    <Toolbar
      on:togglePreview={togglePreview}
      on:insert={(e) => handleInsert(e.detail.before, e.detail.after)}
      on:titleChange={handleTitleChange}
      on:save={forceSave}
      on:import={handleImport}
      on:export={handleExport}
      {showPreview}
      {saveStatus}
      bind:title={noteTitle}
    />

    <div class="content-area" bind:this={contentAreaEl}>
      <!-- Editor pane -->
      <div class="editor-pane" style={showPreview ? `width: ${editorWidthPercent}%` : 'width: 100%'}>
        <MarkdownEditor
          bind:this={markdownEditor}
          content={editorContent}
          on:content-change={handleInput}
          on:scroll={handleEditorScroll}
        />
      </div>

      <!-- Resize handle between editor and preview -->
      {#if showPreview}
        <div class="resize-handle horizontal" on:mousedown={startEditorResize}></div>
      {/if}

      <!-- Preview pane -->
      {#if showPreview}
        <div class="preview-pane" bind:this={previewPaneEl}>
          <PreviewPane content={editorContent} />
        </div>
      {/if}
    </div>
  </div>
</div>

<!-- Toast notification -->
{#if toast.show}
  <div class="toast {toast.type}">
    {toast.message}
  </div>
{/if}

<style>
  .editor-layout {
    display: flex;
    width: 100%;
    height: 100%;
    background: var(--bg-primary);
    color: var(--text-primary);
  }

  .sidebar-container {
    position: relative;
    flex-shrink: 0;
    height: 100%;
    display: flex;
  }

  .sidebar-container > :global(:first-child) {
    flex: 1;
    overflow: hidden;
  }

  .main-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
  }

  .content-area {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .editor-pane {
    height: 100%;
    flex-shrink: 0;
  }

  .preview-pane {
    height: 100%;
    overflow: auto;
    background: var(--bg-primary);
    padding: 2rem;
    flex: 1;
    min-width: 0;
  }

  /* Resize handles */
  .resize-handle {
    flex-shrink: 0;
    transition: background 0.15s;
    z-index: 10;
  }

  .resize-handle.vertical {
    width: 6px;
    height: 100%;
    cursor: col-resize;
    background: var(--border-color);
    position: absolute;
    right: 0;
    top: 0;
  }

  .resize-handle.vertical:hover,
  .resize-handle.vertical:active {
    background: var(--accent-color);
    width: 6px;
  }

  .resize-handle.horizontal {
    width: 6px;
    height: 100%;
    cursor: col-resize;
    background: var(--border-color);
  }

  .resize-handle.horizontal:hover,
  .resize-handle.horizontal:active {
    background: var(--accent-color);
  }

  /* Toast notification */
  .toast {
    position: fixed;
    bottom: 24px;
    right: 24px;
    padding: 12px 24px;
    border-radius: 8px;
    color: #fff;
    font-size: 14px;
    font-weight: 500;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
    z-index: 1000;
    animation: slideIn 0.3s ease;
  }

  .toast.success {
    background: var(--success-color, #22c55e);
  }

  .toast.error {
    background: var(--error-color, #ef4444);
  }

  @keyframes slideIn {
    from {
      transform: translateX(100%);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }
</style>
