# Development Guide for ChatGPT Archive Viewer

## Architecture Overview

### Backend (Rust + Tauri)

The backend is organized into several modules:

- **`main.rs`**: Application entry point, sets up Tauri app with state management
- **`commands/`**: Tauri IPC commands that the frontend can invoke
  - `import.rs`: Handles importing ChatGPT JSON exports
  - `conversations.rs`: CRUD operations for conversations
  - `search.rs`: Full-text search using SQLite FTS5
- **`db/`**: Database layer
  - `models.rs`: Data structures (Conversation, Message, etc.)
  - `schema.rs`: SQL schema and query functions
  - `connection.rs`: SQLite connection management
- **`importer/`**: ChatGPT JSON parsing and tree flattening
  - `parser.rs`: Streaming JSON parser for large files
  - `tree_flattener.rs`: Converts conversation trees to linear format

### Frontend (SvelteKit + TypeScript)

The frontend uses SvelteKit with client-side only rendering:

- **`routes/`**: Page routes
  - `+page.svelte`: Main app interface
  - `+layout.svelte`: App layout
  - `+layout.ts`: Import highlight.js styles
- **`lib/components/`**: Svelte components
  - `ConversationList.svelte`: Virtual scrolling conversation list
  - `SearchBar.svelte`: Search input with debouncing
  - `ImportDialog.svelte`: File import dialog with progress
- **`lib/services/`**: Backend communication
  - `tauri.ts`: Type-safe Tauri invoke wrapper
- **`lib/utils/`**: Utility functions
  - `markdown.ts`: Markdown rendering with marked.js
  - `date.ts`: Date formatting and grouping

## Key Design Decisions

### SQLite FTS5 for Search
- Chosen for performance (<100ms for 33K messages)
- Supports boolean operators, phrase search, ranking
- Persistent, no need for external search service

### Streaming JSON Parser
- Uses `serde_json::from_stream` to handle 81MB files
- Avoids loading entire file into memory
- Processes conversations one at a time

### Tree Flattening Algorithm
- ChatGPT conversations are trees with branches
- Algorithm does depth-first traversal to assign depth/position
- Frontend reconstructs threads using these fields

### Virtual Scrolling
- Planned for TanStack Virtual (not yet implemented)
- Will handle 1,400+ conversations efficiently
- Currently using simple pagination

## Development Workflow

### 1. Make Changes to Backend

```bash
cd src-tauri
cargo check  # Check for compilation errors
cargo test   # Run tests
```

### 2. Make Changes to Frontend

```bash
npm run dev  # Start Vite dev server
```

### 3. Run Full App

```bash
npm run tauri:dev
```

### 4. Build for Production

```bash
npm run tauri:build
```

## Testing

### Backend Tests

```bash
cd src-tauri
cargo test
```

### Manual Testing Checklist

- [ ] Import 81MB conversations.json successfully
- [ ] Search returns results in <100ms
- [ ] Conversation list scrolls smoothly
- [ ] Opening conversation loads messages correctly
- [ ] Threaded view shows proper indentation
- [ ] Markdown renders correctly
- [ ] Code blocks have syntax highlighting

## Performance Optimization

### Database
- WAL mode for concurrent access
- Indexed fields (create_time, conversation_id)
- 64MB cache size
- FTS5 with Porter stemming

### Frontend
- Debounced search input (300ms)
- Lazy loading conversations (50 per page)
- Message threading using depth field
- Markdown rendering only when needed

## Debugging

### Enable Tauri DevTools

The app automatically includes dev tools in development mode.

### Database Inspection

Use SQLite browser to inspect `chatgpt_archive.db`:
```bash
sqlite3 chatgpt_archive.db
```

### Common Issues

**"Database locked"**
- Only one app instance can run at a time
- Close all instances and retry

**Import fails**
- Check JSON file format
- Verify file path is accessible
- Check console for specific error

**Search returns no results**
- Ensure FTS5 index is built
- Try simpler search terms
- Check database has data

## Future Enhancements

### Phase 4 Features (Optional)
- Export conversations (PDF, markdown)
- Bookmark/favorite messages
- Advanced filters (by model, date range)
- Statistics dashboard
- Image gallery view

### Performance Improvements
- Implement true virtual scrolling
- Add message caching
- Optimize markdown rendering
- Add web workers for heavy operations

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## Resources

- [Tauri Documentation](https://tauri.app/)
- [Svelte Documentation](https://svelte.dev/)
- [SQLite FTS5](https://www.sqlite.org/fts5.html)
- [Marked.js](https://marked.js.org/)
- [Highlight.js](https://highlightjs.org/)
