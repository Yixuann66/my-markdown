<script>
  import { onMount, createEventDispatcher, tick } from 'svelte'
  import { EditorView, basicSetup } from 'codemirror'
  import { markdown } from '@codemirror/lang-markdown'
  import { oneDark } from '@codemirror/theme-one-dark'
  import { languages } from '@codemirror/language-data'

  export let content = ''
  let editorContainer
  let editorView = null

  const dispatch = createEventDispatcher()

  // Flag to prevent update loop when we dispatch events
  let isUpdatingFromUser = false

  onMount(() => {
    editorView = new EditorView({
      doc: content,
      extensions: [
        basicSetup,
        markdown({ codeLanguages: languages }),
        oneDark,
        EditorView.updateListener.of((update) => {
          // Handle content changes
          if (update.docChanged && !isUpdatingFromUser) {
            isUpdatingFromUser = true
            const newContent = update.state.doc.toString()
            dispatch('content-change', { content: newContent })
            tick().then(() => {
              isUpdatingFromUser = false
            })
          }

          // Handle scroll for sync scrolling
          if (update.geometryChanged || update.scrollTopChanged) {
            const scroller = editorView?.dom.querySelector('.cm-scroller')
            if (scroller) {
              dispatch('scroll', {
                scrollTop: scroller.scrollTop,
                scrollHeight: scroller.scrollHeight,
                clientHeight: scroller.clientHeight
              })
            }
          }
        })
      ],
      parent: editorContainer
    })
  })

  // Update editor when content prop changes from outside (not from user edit)
  $: if (editorView && !isUpdatingFromUser) {
    const currentContent = editorView.state.doc.toString()
    if (content !== currentContent) {
      editorView.dispatch({
        changes: {
          from: 0,
          to: currentContent.length,
          insert: content
        },
        selection: { anchor: content.length, head: content.length }
      })
    }
  }

  // Function to insert markdown syntax at cursor
  export function insertText(before, after = '') {
    if (!editorView) return

    const selection = editorView.state.selection.main
    const cursor = selection.from
    const selectedText = editorView.state.sliceDoc(selection.from, selection.to)

    editorView.dispatch({
      changes: {
        from: selection.from,
        to: selection.to,
        insert: `${before}${selectedText}${after}`
      }
    })

    // Move cursor to after the inserted text
    const newCursor = cursor + before.length + selectedText.length
    editorView.dispatch({
      selection: { anchor: newCursor, head: newCursor }
    })

    // Focus the editor
    editorView.focus()
  }

  // Get scroll element for sync scrolling
  export function getScrollElement() {
    return editorView?.dom.querySelector('.cm-scroller')
  }
</script>

<div class="markdown-editor" bind:this={editorContainer}></div>

<style>
  .markdown-editor {
    height: 100%;
    width: 100%;
  }

  :global(.markdown-editor .cm-editor) {
    height: 100%;
    font-family: var(--font-mono);
    font-size: 14px;
    background: var(--editor-bg);
  }

  :global(.markdown-editor .cm-scroller) {
    overflow: auto !important;
    height: 100%;
  }

  :global(.markdown-editor .cm-content) {
    padding: 1rem;
    color: var(--text-primary);
  }

  :global(.markdown-editor .cm-gutters) {
    background: var(--bg-secondary);
    border-right: 1px solid var(--border-color);
    color: var(--text-muted);
  }
</style>
