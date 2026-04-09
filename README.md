<div align="center">

# 🧠 VectorChat

### **Fast, Semantic Search for Your ChatGPT Archive**

A blazing-fast desktop application for viewing and searching ChatGPT conversations with **semantic vector search** capabilities.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Tauri](https://img.shields.io/badge/Tauri-2.10-blue)](https://tauri.app/)
[![Svelte](https://img.shields.io/badge/Svelte-5-orange)](https://svelte.dev/)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange)](https://www.rust-lang.org/)
[![Build Status](https://github.com/yourusername/VectorChat/workflows/Build%20Release/badge.svg)](https://github.com/yourusername/VectorChat/actions)
[![Security Audit](https://github.com/yourusername/VectorChat/workflows/Security%20Audit/badge.svg)](https://github.com/yourusername/VectorChat/actions)

[Features](#-features) • [Installation](#-installation) • [Usage](#-usage) • [Development](#-development) • [Contributing](#-contributing)

</div>

---

## 🌟 Features

### 🔍 **Dual Search Modes**
- **Keyword Search**: Fast full-text search using SQLite FTS5
- **Semantic Search**: AI-powered search using vector embeddings (Ollama)

### 🚀 **Performance**
- **Instant startup**: Opens large archives (>1000 conversations) in seconds
- **Real-time search**: Sub-100ms search responses
- **Incremental updates**: Only processes new/changed conversations
- **Smart filtering**: Exclude tool messages, system messages, set quality thresholds

### 📱 **Modern UI**
- **Clean interface**: Minimalist design inspired by ChatGPT
- **Threaded conversations**: See full conversation context with branching
- **Rich rendering**: Markdown support with syntax highlighting and math equations
- **Keyboard shortcuts**: Power-user features (F3 navigation, quick search)

### 🔧 **Developer-Friendly**
- **Standalone CLI tools**: Separate importer and vectorizer utilities
- **Incremental processing**: Resume interrupted operations
- **Open source**: Fully transparent with active development

## 📋 Screenshots

*Coming soon - add screenshots of the search interface, conversation view, and CLI tools*

## 📦 Installation

### Prerequisites

- **Windows 10+** / **macOS 10.15+** / **Linux**
- **[Rust](https://rustup.rs/)** (for building CLI tools)
- **[Node.js 18+](https://nodejs.org/)**
- **[Ollama](https://ollama.ai/)** (for semantic search)

### 1. Clone and Build

```bash
# Clone the repository
git clone https://github.com/yourusername/VectorChat.git
cd VectorChat

# Install dependencies
npm install

# Build the desktop app
npm run tauri build

# Or run in development mode
npm run tauri:dev
```

### 2. Build CLI Tools

```bash
# Build the importer
cd chatgpt-importer
cargo build --release

# Build the vectorizer
cd ../chatgpt-vectorizer
cargo build --release
```

## 🚀 Usage

### Step 1: Export Your ChatGPT Data

1. Go to [ChatGPT Data Export](https://chatgpt.com/api/auth/session)
2. Request your data export (this may take a few hours)
3. Download the `conversations.json` file

### Step 2: Import Your Archive

```bash
# Run the importer (incremental - can be stopped and resumed)
./chatgpt-importer/target/release/chatgpt-importer conversations.json chatgpt_archive.db
```

**Features:**
- ✅ **Incremental**: Only imports new/updated conversations
- ✅ **Resumable**: Press Ctrl+C to stop, restart to continue
- ✅ **Fast**: Processes 1000+ conversations in seconds
- ✅ **Safe**: Won't corrupt existing database

### Step 3: Vectorize for Semantic Search (Optional)

```bash
# Start Ollama first
ollama serve

# Pull the embedding model
ollama pull nomic-embed-text

# Run the vectorizer (also incremental)
./chatgpt-vectorizer/target/release/chatgpt-vectorizer chatgpt_archive.db
```

**Features:**
- ✅ **Smart truncation**: Handles long messages automatically
- ✅ **Retry logic**: Progressive fallback for context length errors
- ✅ **Progress tracking**: See real-time vectorization status
- ✅ **Incremental**: Only processes un-vectorized messages

### Step 4: Launch the App

```bash
# Development mode
npm run tauri:dev

# Or run the built executable
./src-tauri/target/release/vectorchat.exe  # Windows
./src-tauri/target/release/vectorchat      # macOS/Linux
```

## 🎯 Search Modes

### 🔤 Keyword Search
- **Best for**: Exact phrases, code snippets, specific terms
- **How it works**: SQLite FTS5 full-text search
- **Features**: Boolean operators, phrase matching, relevance ranking

### 🧠 Semantic Search
- **Best for**: Concepts, ideas, similar meanings
- **How it works**: Vector embeddings with cosine similarity
- **Requirements**: Ollama running with `nomic-embed-text` model
- **Example**: Search "database optimization" finds "query performance tuning"

## 🎛️ Search Filters

### Quick Presets
- **🗣️ Conversation Only**: Hide tool/system messages
- **🛠️ Include Tools**: Show code execution and commands
- **📚 Everything**: All message types
- **✨ Quality Focus**: Substantive messages only (100+ chars)

### Custom Filters
- **Tool messages**: Include/exclude command execution logs
- **System messages**: Include/exclude system notifications
- **Message length**: Filter by minimum character count

## 🎹 Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `F3` | Next search match |
| `Shift+F3` | Previous search match |
| `Ctrl+G` | Next search match (alternative) |
| `Ctrl+Shift+G` | Previous search match (alternative) |

## 🏗️ Architecture

```
VectorChat/
├── chatgpt-importer/        # Standalone JSON→SQLite importer
├── chatgpt-vectorizer/      # Standalone message vectorizer
├── src-tauri/              # Rust backend (Tauri)
│   ├── src/
│   │   ├── commands/       # IPC commands
│   │   ├── db/             # Database layer
│   │   └── importer/       # Import logic
├── src/                    # SvelteKit frontend
│   ├── lib/
│   │   ├── components/     # UI components
│   │   ├── services/       # API wrappers
│   │   └── utils/          # Utilities
│   └── routes/             # Pages
└── README.md
```

### Technology Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| Desktop | [Tauri 2.10](https://tauri.app/) | Native webview, ~600KB bundle |
| Frontend | [SvelteKit + Svelte 5](https://svelte.dev/) | Reactive UI, fine-grained updates |
| Database | [SQLite + FTS5](https://www.sqlite.org/fts5.html) | Full-text search, ACID compliance |
| Semantic | [Ollama](https://ollama.ai/) | Local vector embeddings |
| Markdown | [marked.js](https://marked.js.org/) + [KaTeX](https://katex.org/) | Rendering + math equations |

## 🔧 Development

### Project Setup

```bash
# Install dependencies
npm install

# Start development server
npm run tauri:dev

# Run tests (when available)
npm test
```

### Building for Production

```bash
# Build desktop app
npm run tauri build

# Output: src-tauri/target/release/bundle/
```

### CLI Tool Development

```bash
# Build importer
cd chatgpt-importer
cargo build --release

# Build vectorizer
cd chatgpt-vectorizer
cargo build --release
```

## 📊 Performance

| Metric | Performance |
|--------|-------------|
| App startup | <2 seconds |
| Import speed | 1000+ conversations/minute |
| Keyword search | <50ms for 33K messages |
| Semantic search | <200ms for 33K messages |
| Memory usage | <200MB |
| Bundle size | ~5MB (uncompressed) |

*Tested on dataset: 1,416 conversations, ~33,000 messages, 81MB JSON export*

## 🤝 Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Areas for Contribution

- 🔍 **Search algorithms**: Improve ranking, add filtering options
- 🎨 **UI/UX**: New themes, layout improvements, accessibility
- 🌍 **Internationalization**: Add language support
- 📱 **Mobile**: React Native or Flutter version
- 🔧 **Features**: Export conversations, statistics dashboard, advanced filters

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [ChatGPT](https://chatgpt.com/) for the amazing platform
- [Tauri](https://tauri.app/) for the excellent desktop framework
- [Ollama](https://ollama.ai/) for local AI model support
- [Svelte](https://svelte.dev/) for the reactive UI framework

## 🙏 FAQ

<details>
<summary><b>How large are the vector embeddings?</b></summary>

Each message uses ~3KB (768 dimensions × 4 bytes). For 33K messages, this is ~100MB additional storage.
</details>

<details>
<summary><b>Can I use different embedding models?</b></summary>

Currently only `nomic-embed-text` is supported, but the vectorizer can be extended to support other Ollama models.
</details>

<details>
<summary><b>Is my data sent to any external services?</b></summary>

No. Everything runs locally on your machine. The only external connection is to your local Ollama instance.
</details>

<details>
<summary><b>How do I update my archive with new conversations?</b></summary>

Simply re-run the importer with your new export. It will automatically detect and import only new/updated conversations.
</details>

---

<div align="center">

**Made with ❤️ by the VectorChat team**

[⭐ Star this repo](https://github.com/yourusername/VectorChat) • [🐛 Report issues](https://github.com/yourusername/VectorChat/issues) • [💡 Suggest features](https://github.com/yourusername/VectorChat/discussions)

</div>
