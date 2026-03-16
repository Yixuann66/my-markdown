# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

My Markdown is an AI-powered Markdown editor built with Tauri (Rust backend + Svelte frontend). It features a three-column editor layout, AI-assisted writing (proofread, summarize, format), and local SQLite storage.

This repository also uses OpenSpec's experimental artifact-driven workflow for managing changes.

---

## Common Commands

### Development
```bash
# Start Tauri development server (Vite + Rust backend)
pnpm tauri dev

# Start Vite frontend only
pnpm dev

# Clean build artifacts
cargo clean
```

### Building
```bash
# Build for production
pnpm tauri build

# Build frontend only
pnpm build
```

### Rust Backend
```bash
# Check Rust code
cargo check

# Run tests
cargo test

# Format Rust code
cargo fmt

# Lint Rust code
cargo clippy
```

### Database Reset
```bash
# Remove local database (notes.db in project root)
rm notes.db
```

---

## Architecture

### Tauri IPC Pattern

The app uses Tauri's IPC (Inter-Process Communication) to bridge Svelte (frontend) and Rust (backend):

**Rust (Backend) - `src-tauri/src/commands/`**
```rust
#[tauri::command]
pub async fn save_note(note: Note) -> Result<i64, String> {
    // Business logic here
    Ok(id)
}
```

**JavaScript (Frontend)**
```javascript
import { invoke } from '@tauri-apps/api/core'
const id = await invoke('save_note', { note: myNote })
```

All commands are registered in `src-tauri/src/main.rs:26-35`:
- `get_notes`, `save_note`, `delete_note`, `search_notes` - Note CRUD
- `complete_text`, `proofread`, `summarize`, `format_markdown` - AI operations

### AI Provider Abstraction

The AI module uses a trait-based architecture for multi-provider support:

**`src-tauri/src/ai/provider.rs`** defines the `Provider` trait that all AI providers implement:

```rust
#[async_trait]
pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn models(&self) -> &[String];
    async fn complete_stream(&self, prompt: &str, model: &str) -> Result<AIStream, ...>;
    async fn complete(&self, prompt: &str, model: &str) -> Result<String, ...>;
    fn is_configured(&self) -> bool;
}
```

Providers are selected by model prefix via `get_provider()` in `provider.rs:44-56`:
- `gpt-*`, `o1-*` → OpenAIProvider
- `claude-*` → AnthropicProvider
- `deepseek-*` → DeepSeekProvider

### Streaming AI Responses

The `complete_text` command in `src-tauri/src/commands/ai_commands.rs:17-31` handles streaming:
1. Gets appropriate provider for model
2. Calls `complete_stream()`
3. Emits `ai:chunk` events as chunks arrive
4. Frontend listens via `app.listen('ai:chunk', ...)`

### Database Layer

SQLite is initialized in `src-tauri/src/db/mod.rs`:
- Database path: `notes.db` in project root (or current working directory)
- Schema: `notes` table with id, title, content, timestamps
- Search indexes on title and content

### Config Management

AI configuration is stored in YAML at `~/.config/my-markdown/ai_config.yaml`:
- Loaded via `config::load_config()` in `src-tauri/src/config/mod.rs`
- Default provider configs are created if file doesn't exist
- API keys can be set via environment variables or config file

---

## Directory Structure

```
my-markdown/
├── src-tauri/                      # Rust backend
│   ├── src/
│   │   ├── main.rs                 # App entry, registers commands, init DB
│   │   ├── commands/               # Tauri command handlers
│   │   │   ├── mod.rs
│   │   │   ├── note_commands.rs    # Note CRUD operations
│   │   │   └── ai_commands.rs      # AI: complete, proofread, summarize, format
│   │   ├── services/               # Business logic layer
│   │   │   ├── note_service.rs     # Note management
│   │   │   └── ai_service.rs       # AI orchestration
│   │   ├── ai/                     # AI module
│   │   │   ├── provider.rs         # Provider trait & get_provider()
│   │   │   ├── providers/          # Provider implementations
│   │   │   │   ├── openai.rs
│   │   │   │   ├── anthropic.rs
│   │   │   │   └── deepseek.rs
│   │   │   └── agents/             # Pre-built AI agents
│   │   │       └── mod.rs          # proofread(), summarize(), format_markdown()
│   │   ├── db/                     # Database layer
│   │   │   └── mod.rs              # SQLite init & connection
│   │   └── config/                 # Configuration
│   │       └── mod.rs              # Load/save ai_config.yaml
│   ├── Cargo.toml                 # Rust dependencies
│   └── tauri.conf.json            # Tauri app configuration
├── src/                            # Svelte frontend
│   ├── routes/
│   │   ├── editor/                 # Main editor page
│   │   │   ├── Editor.svelte
│   │   │   └── components/
│   │   │       ├── MarkdownEditor.svelte   # CodeMirror wrapper
│   │   │       ├── PreviewPane.svelte       # Markdown preview
│   │   │       ├── Sidebar.svelte          # Note list
│   │   │       └── Toolbar.svelte          # Editor toolbar
│   │   └── settings/               # Settings page
│   │       └── Settings.svelte
│   ├── lib/                        # Utilities
│   │   ├── types.js                # Type definitions
│   │   ├── markdown.js             # Markdown helpers
│   │   ├── ai.js                   # AI helpers
│   │   └── storage.js              # Storage helpers
│   ├── App.svelte                 # Root component
│   ├── main.js                    # Entry point
│   └── app.css                    # Global styles
├── openspec/                      # OpenSpec workflow (if used)
│   ├── config.yaml
│   ├── changes/
│   └── specs/
└── package.json                   # Node dependencies & scripts
```

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| Frontend | Svelte 5, CodeMirror 6, marked.js, Vite |
| Backend | Rust, Tauri 2.0, tokio |
| Database | SQLite (rusqlite) |
| AI HTTP | reqwest, futures (for streaming) |
| Config | serde_yaml, dirs |
| Logging | tracing, tracing-subscriber |

---

## OpenSpec Workflow (Optional)

If using OpenSpec for change management:

```bash
/opsx:new       # Start a new change
/opsx:continue  # Create next artifact
/opsx:ff        # Fast-forward through all artifacts
/opsx:sync      # Sync delta specs to main specs
/opsx:verify    # Verify implementation
/opsx:archive   # Archive completed change
```

Schema: `spec-driven` → proposal → tasks → implementation-plan → verification-plan → test-plan

---

## Error Handling Patterns

**Rust backend** uses `Result<T, String>` for Tauri commands:
```rust
pub async fn some_command() -> Result<ResponseType, String> {
    some_async_fn().await.map_err(|e| e.to_string())?
}
```

**Frontend** should catch errors from `invoke()`:
```javascript
try {
  const result = await invoke('command_name', { param })
} catch (error) {
  console.error('Command failed:', error)
}
```
