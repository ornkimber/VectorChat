# Claude Code Context for ChatGPT Archive Viewer

## Project Overview

This is a Tauri 2.x + SvelteKit desktop application for viewing and searching ChatGPT conversation archives. It handles large exports (81MB+) with thousands of conversations efficiently.

## Project Structure

```
chatarchive/
├── src/                      # SvelteKit frontend (TypeScript)
│   ├── lib/
│   │   ├── components/       # Svelte UI components
│   │   ├── services/         # Tauri IPC wrapper
│   │   └── utils/            # Utilities (markdown, date)
│   └── routes/               # SvelteKit pages
├── src-tauri/                # Rust backend
│   ├── src/
│   │   ├── commands/         # Tauri IPC commands
│   │   ├── db/               # Database layer
│   │   └── importer/         # JSON import & tree flattening
│   └── Cargo.toml            # Rust dependencies
└── package.json              # Node dependencies
```

## Technology Stack

- **Desktop**: Tauri 2.10 (Rust, native webview)
- **Frontend**: SvelteKit + Svelte 5 + TypeScript
- **Database**: SQLite with FTS5 full-text search
- **Markdown**: marked.js + highlight.js
- **Build**: Vite + cargo

## Key Features Implemented

✅ **Core Infrastructure**
- Tauri 2.x + SvelteKit project structure
- SQLite database with conversations/messages tables
- FTS5 full-text search index
- Tauri IPC commands for frontend-backend communication

✅ **Data Import**
- Streaming JSON parser for 81MB files
- Tree flattening algorithm for ChatGPT's conversation structure
- Progress tracking during import

✅ **Frontend UI**
- Conversation list with pagination
- Search bar with debouncing
- Conversation detail view with threaded messages
- Import dialog with file picker

✅ **Search & Rendering**
- Full-text search across all messages
- Markdown rendering with syntax highlighting
- Date formatting and grouping utilities

## Running the Project

### Development
```bash
npm run tauri:dev
```

### Build
```bash
npm run tauri:build
```

## Important Notes

1. **Rust Required**: The backend requires Rust to be installed
2. **Database**: Creates `chatgpt_archive.db` on first run
3. **Import**: User needs to provide ChatGPT export JSON file
4. **Performance**: Optimized for 1,400+ conversations, 33K+ messages

## Common Tasks

- **Add new Tauri command**: Create in `src-tauri/src/commands/`, register in `main.rs`
- **Add new component**: Create in `src/lib/components/`
- **Modify database schema**: Edit `src-tauri/src/db/schema.rs`
- **Update UI**: Modify components in `src/lib/components/` or routes in `src/routes/`

## File Context

Key files for understanding the codebase:
- `src-tauri/src/main.rs` - Application entry point
- `src-tauri/src/db/schema.rs` - Database schema and queries
- `src-tauri/src/importer/tree_flattener.rs` - Conversation tree logic
- `src/routes/+page.svelte` - Main application UI
- `src/lib/services/tauri.ts` - Type-safe API wrapper

## Troubleshooting

- **"cargo not found"**: Install Rust from rustup.rs
- **Build fails**: Run `npm install` and check Rust is installed
- **Database errors**: Delete `chatgpt_archive.db` and restart app
- **Import fails**: Verify JSON file format from ChatGPT export
