# VectorChat

Fast desktop app for searching ChatGPT conversations with semantic vector search.

[![MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Build](https://github.com/yourusername/VectorChat/workflows/Build%20Release/badge.svg)](https://github.com/yourusername/VectorChat/actions)

## What It Does

- **Keyword search**: SQLite FTS5, instant results
- **Semantic search**: Vector embeddings (Ollama), finds related concepts
- **Handles large archives**: Tested with 1,400+ conversations, 33,000+ messages
- **Fast**: <100ms search, <2s startup, <200MB memory
- **Privacy**: Everything runs locally

## Quick Start

### 1. Install Requirements
- Rust (for CLI tools)
- Node.js 18+
- Ollama (for semantic search): `ollama pull nomic-embed-text`

### 2. Build
```bash
git clone https://github.com/yourusername/VectorChat.git
cd VectorChat
npm install
npm run tauri build

# Build CLI tools
cd chatgpt-importer && cargo build --release
cd ../chatgpt-vectorizer && cargo build --release
```

### 3. Import Your Data
```bash
# Export from ChatGPT, then run:
./chatgpt-importer/target/release/chatgpt-importer conversations.json chatgpt_archive.db
```

### 4. Vectorize (Optional, for semantic search)
```bash
ollama serve
./chatgpt-vectorizer/target/release/chatgpt-vectorizer chatgpt_archive.db
```

### 5. Run
```bash
npm run tauri:dev
# or run the built executable
```

## How It Works

### Components
- **VectorChat**: Desktop app (Tauri + SvelteKit)
- **chatgpt-importer**: JSON → SQLite, incremental, resumable
- **chatgpt-vectorizer**: Message → embeddings, incremental

### Search Modes
- **Keyword**: Exact phrase matching via SQLite FTS5
- **Semantic**: Vector similarity search via Ollama embeddings

### Filters
- Exclude tool messages (code execution logs)
- Exclude system messages
- Minimum message length

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Desktop | Tauri 2.10 |
| Frontend | SvelteKit + Svelte 5 |
| Database | SQLite + FTS5 |
| Semantic | Ollama (nomic-embed-text) |
| Language | Rust + TypeScript |

## Performance

| Metric | Result |
|--------|--------|
| Import | 1000+ convs/minute |
| Keyword search | <50ms (33K messages) |
| Semantic search | <200ms (33K messages) |
| Memory | <200MB |
| Bundle size | ~5MB |

*Tested on 1,416 conversations, ~33,000 messages, 81MB JSON export*

## Keyboard Shortcuts

- `F3`: Next match
- `Shift+F3`: Previous match
- `Ctrl+G`: Next match (alternative)

## Project Structure

```
VectorChat/
├── chatgpt-importer/     # Standalone importer
├── chatgpt-vectorizer/   # Standalone vectorizer
├── src-tauri/           # Rust backend
├── src/                 # SvelteKit frontend
└── README.md
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT - see [LICENSE](LICENSE) file.