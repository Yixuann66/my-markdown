# Learning Guide - My Markdown Project

This guide is for beginners who want to learn **Tauri**, **Rust**, and **AI Agent Development** through this project.

## Prerequisites Knowledge

Before diving in, you should have:
- Basic JavaScript knowledge
- Understanding of HTML/CSS
- Basic programming concepts (variables, functions, loops)

## Learning Path

### Module 1: Understanding the Architecture (1-2 days)

**Goal**: Understand how Tauri apps work

**Key Concepts**:
- **Frontend (Svelte)**: Runs in a webview (Chromium)
- **Backend (Rust)**: Native code with system access
- **IPC (Inter-Process Communication)**: Frontend ↔ Backend communication

**Files to study**:
1. `src-tauri/tauri.conf.json` - App configuration
2. `src/main.js` - Frontend entry point
3. `src-tauri/src/main.rs` - Backend entry point
4. `src-tauri/src/commands/` - IPC bridge

**Exercise**: Trace a click event from Svelte button → Tauri command → Rust function → Return value

---

### Module 2: Rust Basics (3-5 days)

**Goal**: Understand the Rust code in the project

**Key Concepts**:

#### 1. Ownership & Borrowing
```rust
// src-tauri/src/services/note_service.rs
// Notice how `note` is moved into the function
pub fn save_note(note: NoteData) -> Result<i64> {
    // note is owned here
}
```

#### 2. Result Type for Error Handling
```rust
// Rust doesn't use exceptions!
pub fn get_notes() -> Result<Vec<Note>> {
    // Ok(...) for success, Err(...) for failure
}
```

#### 3. Traits (like interfaces)
```rust
// src-tauri/src/ai/provider.rs
// All AI providers implement this trait
pub trait Provider {
    fn name(&self) -> &str;
    async fn complete(&self, prompt: &str) -> Result<String>;
}
```

**Resources**:
- [Rust Book - Chapter 4: Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust Book - Chapter 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

---

### Module 3: Tauri Commands (2-3 days)

**Goal**: Learn how to expose Rust functions to JavaScript

**Pattern**:
```rust
// Backend (Rust)
#[tauri::command]
pub async fn save_note(note: Note) -> Result<i64, String> {
    // Your logic here
    Ok(id)
}

// Frontend (JavaScript)
import { invoke } from '@tauri-apps/api/core'
const id = await invoke('save_note', { note: myNote })
```

**Exercise**: Create a new command `get_word_count` that counts words in a note

---

### Module 4: Svelte Fundamentals (2-3 days)

**Goal**: Understand the frontend code

**Key Concepts**:

#### 1. Reactive Statements
```javascript
// src/routes/editor/Editor.svelte
$: {
  if (currentNote) {
    editorContent = currentNote.content || ''
  }
}
// This runs whenever currentNote changes
```

#### 2. Props and Events
```svelte
<!-- Receiving data -->
export let notes = []

<!-- Emitting events -->
<script>
  import { createEventDispatcher }
  const dispatch = createEventDispatcher()
  function onSomething() {
    dispatch('delete', noteId)
  }
</script>

<!-- Parent -->
<NoteItem on:delete={handleDelete} />
```

**Resources**:
- [Svelte Tutorial](https://svelte.dev/tutorial/basics)

---

### Module 5: CodeMirror Integration (1-2 days)

**Goal**: Understand how the editor works

**Key File**: `src/routes/editor/components/MarkdownEditor.svelte`

**Key Points**:
- CodeMirror is a programmable text editor
- It uses extensions for features
- We listen to update events to sync with Svelte

**Exercise**: Add a word count display that updates as you type

---

### Module 6: Database with SQLite (2-3 days)

**Goal**: Learn to store data locally

**Key File**: `src-tauri/src/db/mod.rs`

**Pattern**:
```rust
// 1. Create connection
let conn = Connection::open(db_path)?;

// 2. Execute SQL
conn.execute(
    "CREATE TABLE IF NOT EXISTS notes (...)",
    [],
)?;

// 3. Query data
let stmt = conn.prepare("SELECT * FROM notes")?;
```

**Exercise**: Add a `tags` table and associate tags with notes

---

### Module 7: AI Integration (3-5 days)

**Goal**: Learn to build AI features

**Key Files**:
- `src-tauri/src/ai/provider.rs` - The abstraction
- `src-tauri/src/ai/providers/openai.rs` - OpenAI implementation
- `src-tauri/src/ai/agents/mod.rs` - AI agents

**Key Pattern - Provider Trait**:
```rust
// Define what all AI providers must do
pub trait Provider {
    async fn complete(&self, prompt: &str) -> Result<String>;
}

// Implement for each provider
impl Provider for OpenAIProvider {
    async fn complete(&self, prompt: &str) -> Result<String> {
        // Make HTTP request to OpenAI
    }
}
```

**Exercise**: Create a new agent `simplify_text` that rewrites text in simpler language

---

### Module 8: Streaming Responses (2-3 days)

**Goal**: Learn to handle streaming AI responses

**Key File**: `src-tauri/src/ai/providers/openai.rs`

**Pattern**:
```rust
// Send stream=true in request
// Parse SSE (Server-Sent Events)
// Emit chunks as they arrive
```

**Exercise**: Add a typing indicator in the UI while AI is streaming

---

## Practice Projects

After learning each module, try these mini-projects:

1. **After Module 3**: Add a "duplicate note" command
2. **After Module 4**: Add a dark/light theme toggle
3. **After Module 5**: Add line numbers to the editor
4. **After Module 6**: Add a "notes by date" filter
5. **After Module 7**: Add an "expand this section" AI agent

## Debugging Tips

### Rust compilation errors
- Read them carefully - they're very helpful
- The `?` operator propagates errors
- Check for missing imports

### JavaScript errors
- Use browser DevTools Console
- Check `src/main.js` for entry point issues
- Verify imports are correct

### Database issues
- Delete `notes.db` to reset
- Check SQL syntax
- Verify column names match

## Common Patterns in This Project

### 1. Error Handling (Rust)
```rust
pub fn some_function() -> Result<Type, String> {
    match some_operation() {
        Ok(value) => Ok(process(value)),
        Err(e) => Err(format!("Failed: {}", e)),
    }
}
```

### 2. Async Operations
```rust
#[tauri::command]
pub async fn async_operation() -> Result<String, String> {
    let result = some_async_fn().await.map_err(|e| e.to_string())?;
    Ok(result)
}
```

### 3. Svelte Reactivity
```javascript
// Derived values
$: wordCount = content.split(/\s+/).length

// Side effects
$: if (content !== lastContent) {
  saveContent(content)
  lastContent = content
}
```

## Additional Resources

- [Tauri Docs](https://tauri.app/v1/guides/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Svelte Docs](https://svelte.dev/docs)
- [OpenAI API Docs](https://platform.openai.com/docs/api-reference)
- [Anthropic API Docs](https://docs.anthropic.com/claude/reference/getting-started-with-the-api)

## Tips for Beginners

1. **Don't try to understand everything at once** - Focus on one module at a time
2. **Modify code and see what breaks** - Best way to learn
3. **Read the compiler errors** - Rust's error messages are excellent
4. **Use `dbg!()` macro** - Like `console.log()` for Rust
5. **Build incrementally** - Test each piece before moving on

Happy coding! 🚀
