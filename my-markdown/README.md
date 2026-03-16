# My Markdown - AI-Powered Markdown Editor

A Mac本地运行的 Markdown 工具，包含完整的编辑、笔记管理、写作助手功能，并集成 AI 辅助修改、总结和整理文档的能力。

## Features

- **三栏布局** - 侧边栏笔记管理 + 编辑器 + 实时预览
- **CodeMirror 6** - 强大的 Markdown 编辑体验
- **AI 辅助** - 语法纠错、润色、摘要、格式化
- **多模型支持** - OpenAI, Anthropic, DeepSeek, Ollama
- **本地存储** - SQLite 数据库，数据安全
- **搜索功能** - 快速查找笔记

## Tech Stack

### Frontend
- **Svelte 5** - 响应式前端框架
- **CodeMirror 6** - 代码/Markdown 编辑器
- **marked.js** - Markdown 解析
- **Vite** - 构建工具

### Backend (Rust)
- **Tauri 2.0** - 跨平台应用框架
- **tokio** - 异步运行时
- **reqwest** - HTTP 客户端
- **rusqlite** - SQLite 数据库
- **serde** - 序列化

## Prerequisites

1. **Node.js** (18+)
   ```bash
   # Using Homebrew on macOS
   brew install node
   ```

2. **Rust** (1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

3. **pnpm** (推荐) 或 npm
   ```bash
   npm install -g pnpm
   ```

## Installation

### 1. Clone the repository
```bash
cd my-markdown
```

### 2. Install frontend dependencies
```bash
pnpm install
# or
npm install
```

### 3. Install Tauri CLI
```bash
pnpm add -D @tauri-apps/cli
# or
npm install -D @tauri-apps/cli
```

### 4. (Optional) Generate proper app icons
For production builds, generate proper icon files:
```bash
# Visit https://icon.kitchen or use other tools
# Replace placeholder icons in src-tauri/icons/
```

## Development

### Start development server
```bash
pnpm tauri dev
# or
npm run tauri dev
```

This will:
1. Start the Vite dev server (http://localhost:5173)
2. Compile and run the Rust backend
3. Open the Tauri window

### Available scripts

| Command | Description |
|---------|-------------|
| `pnpm dev` | Start Vite dev server only |
| `pnpm build` | Build for production |
| `pnpm tauri dev` | Start Tauri development |
| `pnpm tauri build` | Build production app |

## Project Structure

```
my-markdown/
├── src-tauri/                      # Rust 后端
│   ├── src/
│   │   ├── main.rs                 # 应用入口
│   │   ├── commands/               # Tauri 命令
│   │   │   ├── mod.rs
│   │   │   ├── note_commands.rs    # 笔记 CRUD
│   │   │   └── ai_commands.rs      # AI 相关命令
│   │   ├── services/               # 业务逻辑
│   │   │   ├── note_service.rs     # 笔记服务
│   │   │   └── ai_service.rs       # AI 服务
│   │   ├── ai/                     # AI 模块
│   │   │   ├── provider.rs         # Provider 抽象
│   │   │   ├── providers/          # 具体实现
│   │   │   │   ├── openai.rs
│   │   │   │   ├── anthropic.rs
│   │   │   │   └── deepseek.rs
│   │   │   └── agents/             # AI Agent
│   │   ├── db/                     # 数据库
│   │   │   └── mod.rs              # SQLite 初始化
│   │   └── config/                 # 配置
│   │       └── mod.rs              # AI 配置管理
│   ├── resources/
│   │   └── config/ai_config.yaml   # AI 配置模板
│   ├── Cargo.toml                 # Rust 依赖
│   └── tauri.conf.json            # Tauri 配置
├── src/                            # Svelte 前端
│   ├── routes/
│   │   ├── editor/                 # 编辑器页面
│   │   │   ├── Editor.svelte
│   │   │   └── components/
│   │   │       ├── MarkdownEditor.svelte
│   │   │       ├── PreviewPane.svelte
│   │   │       ├── Sidebar.svelte
│   │   │       └── Toolbar.svelte
│   │   └── settings/               # 设置页面
│   │       └── Settings.svelte
│   ├── lib/                        # 工具函数
│   │   ├── types.js
│   │   ├── markdown.js
│   │   ├── ai.js
│   │   └── storage.js
│   ├── App.svelte                 # 根组件
│   ├── main.js                    # 入口文件
│   └── app.css                    # 全局样式
├── package.json                   # Node 依赖
├── vite.config.js                 # Vite 配置
└── README.md                      # 本文件
```

## AI Configuration

### Setting up API Keys

1. Open the Settings page in the app
2. Enter your API keys for the desired providers:

| Provider | Key Variable | Get Key From |
|----------|--------------|--------------|
| OpenAI | `OPENAI_API_KEY` | https://platform.openai.com/api-keys |
| Anthropic | `ANTHROPIC_API_KEY` | https://console.anthropic.com/ |
| DeepSeek | `DEEPSEEK_API_KEY` | https://platform.deepseek.com/ |

Or configure via environment variables:
```bash
export OPENAI_API_KEY="sk-..."
export ANTHROPIC_API_KEY="sk-ant-..."
export DEEPSEEK_API_KEY="..."
```

### Using Ollama (Local)

1. Install Ollama: https://ollama.ai/
2. Pull a model: `ollama pull llama2`
3. Ollama runs on `http://localhost:11434`

## Learning Roadmap

### Phase 1: Rust Basics
- Ownership, borrowing, lifetimes
- Trait system
- Error handling with `Result`
- Async/await with tokio

### Phase 2: Tauri
- IPC (Inter-Process Communication)
- Tauri Commands
- File system access
- Window management

### Phase 3: Svelte
- Reactive statements (`$:`)
- Components and props
- Event handling
- Stores

### Phase 4: AI Integration
- REST API calls with reqwest
- Streaming responses
- Prompt engineering
- Agent architecture

### Phase 5: Database
- SQLite with rusqlite
- Schema migrations
- Query optimization

## Troubleshooting

### Build errors
```bash
# Clean and rebuild
cargo clean
pnpm run tauri build
```

### Port already in use
```bash
# Kill process on port 5173
lsof -ti:5173 | xargs kill -9
```

### Database issues
```bash
# Remove local database
rm notes.db
```

## Contributing

As a learning project, feel free to:
1. Experiment with the code
2. Add new features
3. Try different AI models
4. Improve the UI/UX

## License

MIT License - feel free to use this as a learning resource!
