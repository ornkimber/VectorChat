<script lang="ts">
	import ConversationList from '$lib/components/ConversationList.svelte';
	import EnhancedSearchBar from '$lib/components/EnhancedSearchBar.svelte';
	import SearchResultsViewer from '$lib/components/SearchResultsViewer.svelte';
	import SearchFilters from '$lib/components/SearchFilters.svelte';
	import SearchGuide_ from '$lib/utils/SearchGuide.svelte';
	import { onMount } from 'svelte';
	import { api, type Conversation, type ConversationDetail, type SearchResult, type VectorizationStatus } from '$lib/services/tauri';
	import katex from 'katex';

	// Keyboard shortcuts
	let showKeyboardShortcuts = false;

	let conversations: Conversation[] = [];
	let selectedConversation: ConversationDetail | null = null;
	let searchResults: SearchResult[] = [];
	let query = '';
	let totalCount = 0;
	let loading = false;
	let loadingDetail = false;
	let currentPage = 0;
	let databaseExists = false;
	let searchMode: 'keyword' | 'semantic' = 'keyword';
	let vectorizationStatus: VectorizationStatus | null = null;
	let showSearchGuide = false;
	let isSearching = false;
	let includeToolMessages = false;
	let includeSystemMessages = false;
	let minMessageLength = 50;
	let compactMode = false;
	let searchBarExpanded = false;

	// Search match focusing
	let currentMatches: number[] = [];
	let currentMatchIndex = 0;
	let currentSearchQuery = '';
	let focusedMessageId: string | null = null;
	const pageSize = 50;

	onMount(async () => {
		await checkDatabase();
		if (databaseExists) {
			await loadConversations();
			await checkVectorizationStatus();
		}

		// Add keyboard shortcuts for match navigation
		const handleKeydown = (e: KeyboardEvent) => {
			if (e.key === 'F3' || (e.ctrlKey && e.key === 'g')) {
				e.preventDefault();
				if (e.shiftKey) {
					previousMatch(); // Shift+F3 = previous match
				} else {
					nextMatch(); // F3 = next match
				}
			}
		};

		window.addEventListener('keydown', handleKeydown);

	return () => {
			window.removeEventListener('keydown', handleKeydown);
		};
	});

	async function checkDatabase() {
		try {
			databaseExists = await api.checkDatabase();
		} catch (error) {
			console.error('Failed to check database:', error);
		}
	}

	async function checkVectorizationStatus() {
		try {
			vectorizationStatus = await api.checkVectorizationStatus();
		} catch (error) {
			console.error('Failed to check vectorization status:', error);
		}
	}

	async function loadConversations() {
		loading = true;
		try {
			const count = await api.getConversationCount();
			totalCount = count;
			const convs = await api.listConversations(currentPage * pageSize, pageSize);
			conversations = [...conversations, ...convs];
		} catch (error) {
			console.error('Failed to load conversations:', error);
		} finally {
			loading = false;
		}
	}

	function loadMore() {
		currentPage++;
		loadConversations();
	}

	async function handleSearch(event: CustomEvent<{ query: string, mode: 'keyword' | 'semantic' }>) {
		const { query, mode } = event.detail;
		if (!query.trim()) {
			// Reset to normal list
			currentPage = 0;
			conversations = [];
			searchResults = [];
			isSearching = false;
			await loadConversations();
			return;
		}

		isSearching = true;
		loading = true;
		try {
			let results;
			if (mode === 'semantic') {
				// Check if vectorization is available
				if (!vectorizationStatus?.has_vectors || vectorizationStatus.vectorized_messages === 0) {
					alert('Semantic search requires vectorized messages. Please run the vectorizer first.');
					loading = false;
					return;
				}
				results = await api.searchConversationsSemantic(
					query,
					50,
					includeToolMessages,
					includeSystemMessages,
					minMessageLength
				);
			} else {
				results = await api.searchConversations(query);
				// Apply client-side filtering for keyword search
				results = results.filter(result => {
					const includeTool = includeToolMessages || result.author_role !== 'tool';
					const includeSystem = includeSystemMessages || result.author_role !== 'system';
					const minLength = result.content.length >= minMessageLength;
					return includeTool && includeSystem && minLength;
				});
			}

			searchResults = results;

			// Also transform search results into conversation format for the list view
			const uniqueConversations = new Map<string, Conversation>();
			for (const r of results) {
				if (!uniqueConversations.has(r.conversation_id)) {
					uniqueConversations.set(r.conversation_id, {
						id: r.conversation_id,
						title: r.conversation_title,
						preview: r.content,
						create_time: 0,
						update_time: 0,
						message_count: 0
					} as any);
				}
			}
			conversations = Array.from(uniqueConversations.values());
		} catch (error) {
			console.error('Search failed:', error);
			alert(`Search failed: ${error}`);
		} finally {
			loading = false;
		}
	}

	function selectSearchResult(event: { result: SearchResult, matches: number[], searchQuery: string, searchMode: 'keyword' | 'semantic' }) {
		const { result, matches, searchQuery, searchMode } = event;

		// Store match information
		currentMatches = matches;
		currentMatchIndex = 0;
		currentSearchQuery = searchQuery;

		selectConversation(result.conversation_id);

		// After conversation loads, focus on the first match
		if (matches.length > 0) {
			focusedMessageId = result.message_id;
		}
	}

	function clearSearch() {
		query = '';
		searchResults = [];
		isSearching = false;
		currentMatches = [];
		currentMatchIndex = 0;
		currentSearchQuery = '';
		focusedMessageId = null;
		currentPage = 0;
		conversations = [];
		loadConversations();
	}

	function nextMatch() {
		if (currentMatches.length === 0) return;
		currentMatchIndex = (currentMatchIndex + 1) % currentMatches.length;
		focusOnCurrentMatch();
	}

	function previousMatch() {
		if (currentMatches.length === 0) return;
		currentMatchIndex = (currentMatchIndex - 1 + currentMatches.length) % currentMatches.length;
		focusOnCurrentMatch();
	}

	function focusOnCurrentMatch() {
		if (!selectedConversation || currentMatches.length === 0) return;

		// Find the message that contains the current match
		const matchPosition = currentMatches[currentMatchIndex];
		let currentPosition = 0;

		for (const msg of selectedConversation.messages) {
			if (msg.content.length >= matchPosition) {
				currentPosition += msg.content.length;
				if (currentPosition > matchPosition) {
					// This message contains the match
					focusedMessageId = msg.id;

					// Scroll to the focused message
					setTimeout(() => {
						const element = document.getElementById(`message-${msg.id}`);
						if (element) {
							element.scrollIntoView({ behavior: 'smooth', block: 'center' });
						}
					}, 100);
					break;
				}
			}
			currentPosition += msg.content.length;
		}
	}

	async function selectConversation(id: string) {
		console.log('selectConversation called with id:', id);
		loadingDetail = true;
		try {
			selectedConversation = await api.getConversation(id);
			console.log('Conversation loaded:', selectedConversation?.conversation?.title);

			// Clear search state when manually selecting a conversation
			if (isSearching && !focusedMessageId) {
				// This is a manual selection from the list, not a search result click
				// Keep search state for now
			}

			// Scroll to focused message after conversation loads
			if (focusedMessageId) {
				setTimeout(() => {
					const element = document.getElementById(`message-${focusedMessageId}`);
					if (element) {
						element.scrollIntoView({ behavior: 'smooth', block: 'center' });
					}
				}, 200);
			}
		} catch (error) {
			console.error('Failed to load conversation:', error);
		} finally {
			loadingDetail = false;
		}
	}

	function renderMarkdown(content: string, highlightQuery: string = ''): string {
		if (!content) return '';

		// Escape HTML first to prevent XSS
		let html = content
			.replace(/&/g, '&amp;')
			.replace(/</g, '&lt;')
			.replace(/>/g, '&gt;');

		// Highlight search matches if provided
		if (highlightQuery && searchMode === 'keyword') {
			const regex = new RegExp(`(${escapeRegex(highlightQuery)})`, 'gi');
			html = html.replace(regex, '<mark class="search-match">$1</mark>');
		}

		// Math equations (must be processed before code blocks)
		// Block math: $$...$$ or \[...\]
		html = html.replace(/\$\$([^$]+)\$\$/g, (match, equation) => {
			try {
				return katex.renderToString(equation, { displayMode: true });
			} catch (e) {
				return match; // Fallback if rendering fails
			}
		});

		html = html.replace(/\\\[(.+?)\\\]/gs, (match, equation) => {
			try {
				return katex.renderToString(equation, { displayMode: true });
			} catch (e) {
				return match;
			}
		});

		// Inline math: $...$ or \(...\)
		html = html.replace(/\$([^$]+)\$/g, (match, equation) => {
			try {
				return katex.renderToString(equation, { displayMode: false });
			} catch (e) {
				return match;
			}
		});

		html = html.replace(/\\\((.+?)\\\)/g, (match, equation) => {
			try {
				return katex.renderToString(equation, { displayMode: false });
			} catch (e) {
				return match;
			}
		});

		// Code blocks (must be after math to avoid conflicts)
		html = html.replace(/```(\w*)\n([\s\S]*?)```/g, '<pre><code class="language-$1">$2</code></pre>');

		// Inline code
		html = html.replace(/`([^`]+)`/g, '<code>$1</code>');

		// Bold
		html = html.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');

		// Italic
		html = html.replace(/\*([^*]+)\*/g, '<em>$1</em>');

		// Headers
		html = html.replace(/^### (.+)$/gm, '<h3>$1</h3>');
		html = html.replace(/^## (.+)$/gm, '<h2>$1</h2>');
		html = html.replace(/^# (.+)$/gm, '<h1>$1</h1>');

		// Links
		html = html.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank">$1</a>');

		// Line breaks and paragraphs
		html = html.replace(/\n\n/g, '</p><p>');
		html = html.replace(/\n/g, '<br>');

		// Wrap in paragraph if not already wrapped
		if (!html.startsWith('<')) {
			html = '<p>' + html + '</p>';
		}

		return html;
	}

	function escapeRegex(string: string): string {
		return string.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	}
</script>

<div class="app-container" class:compact={compactMode}>
	<!-- Horizontal Search Bar -->
	<header class="top-search-bar">
		<div class="search-bar-container">
			<div class="search-input-wrapper">
				<input
					type="text"
					bind:value={query}
					placeholder="Search conversations..."
					class:searching={isSearching}
					on:keydown={(e) => e.key === 'Enter' && handleSearch(new CustomEvent('search', { detail: { query, mode: searchMode } }))}
			/>
			<button
				class="search-toggle-btn"
				on:click={() => searchBarExpanded = !searchBarExpanded}
				title="Toggle search options"
			>
				{searchBarExpanded ? '▲' : '▼'}
			</button>
		</div>

			{#if searchBarExpanded}
				<div class="search-options">
					<div class="search-mode-toggle">
						<button
							class="mode-btn {searchMode === 'keyword' ? 'active' : ''}"
							on:click={() => searchMode = 'keyword'}
						>
							🔍 Keyword
						</button>
						<button
							class="mode-btn {searchMode === 'semantic' ? 'active' : ''}"
							on:click={() => searchMode = 'semantic'}
						>
							🧠 Semantic
						</button>
					</div>

					{#if searchMode === 'semantic' && vectorizationStatus}
						<div class="vectorization-status">
							{Math.round(vectorizationStatus.vectorized_messages / vectorizationStatus.total_messages * 100)}% vectorized
						</div>
					{/if}
				</div>
			{/if}
		</div>

		<div class="top-bar-actions">
			<button
				class="icon-btn"
				on:click={() => compactMode = !compactMode}
				title={compactMode ? 'Normal mode' : 'Compact mode'}
			>
				{compactMode ? '📐' : '📏'}
			</button>
			<button
				class="icon-btn"
				on:click={() => showSearchGuide = true}
				title="Search help"
			>
				❓
			</button>
		</div>
	</header>

	<aside class="sidebar">
		<header class="sidebar-header">
			<h1>Archive</h1>
			<div class="database-info">
				{#if databaseExists}
					<span class="status-ready">✓ Ready</span>
				{:else}
					<span class="status-missing">⚠ No DB</span>
				{/if}
			</div>
		</header>

		{#if searchBarExpanded}
			<SearchFilters
				bind:includeToolMessages
				bind:includeSystemMessages
				bind:minMessageLength
				on:change={() => {
					if (isSearching && query.trim()) {
						handleSearch(new CustomEvent('search', { detail: { query, mode: searchMode } }));
					}
				}}
			/>
		{/if}

		{#if isSearching && searchResults.length > 0}
			<SearchResultsViewer
				results={searchResults}
				{searchMode}
				searchQuery={query}
				on:select={(e) => selectSearchResult(e.detail)}
			/>
		{/if}

		<div class="conversation-count">
			{#if isSearching}
				{searchResults.length} search results
			{:else if databaseExists}
				{totalCount} conversations
			{:else}
				Run the importer first
			{/if}
		</div>

		<ConversationList
			{conversations}
			{loading}
			onselect={selectConversation}
			onloadmore={loadMore}
		/>
	</aside>

	<main class="main-content">
		{#if !databaseExists}
			<div class="empty-state">
				<h2>Database Not Found</h2>
				<p>Please run the standalone importer first:</p>
				<pre>./chatgpt-importer conversations.json chatgpt_archive.db</pre>
			</div>
		{:else if loadingDetail}
			<div class="loading-state">
				<div class="spinner-large"></div>
				<span>Loading conversation...</span>
			</div>
		{:else if selectedConversation}
			<div class="conversation-detail">
				<header class="conversation-header">
					<h1>{selectedConversation.conversation.title}</h1>
					<div class="conversation-meta">
						<span>{selectedConversation.messages.length} messages</span>
					</div>
				</header>

				<div class="messages-container">
					{#if currentMatches.length > 0}
						<div class="match-navigation">
							<span class="match-info">
								{currentMatchIndex + 1} of {currentMatches.length} matches
							</span>
							<div class="match-controls">
								<button on:click={previousMatch} disabled={currentMatches.length === 0}>
									⬅️ Previous
								</button>
								<button on:click={nextMatch} disabled={currentMatches.length === 0}>
									Next ➡️
								</button>
							</div>
							<span class="keyboard-shortcut-hint">
								F3 to navigate • Shift+F3 for reverse
							</span>
						</div>
					{/if}

					{#each selectedConversation.messages as msg}
						{#if msg.content.trim() !== '' && msg.author_role !== 'system'}
							<div class="message {focusedMessageId === msg.id ? 'focused' : ''}" style="margin-left: {msg.depth * 20}px" id="message-{msg.id}">
								<div class="message-header">
									<span class="message-role">{msg.author_role}</span>
									<span class="message-time">
										{new Date(msg.create_time * 1000).toLocaleString()}
									</span>
								</div>
								<div class="message-content">
									{@html renderMarkdown(msg.content, currentSearchQuery)}
								</div>
							</div>
						{/if}
					{/each}
				</div>
			</div>
		{:else}
			<div class="empty-state">
				<h2>Select a conversation to view</h2>
				<p>Choose from your ChatGPT conversation history on the left</p>
			</div>
		{/if}
	</main>

	<SearchGuide_ bind:show={showSearchGuide} on:close={() => showSearchGuide = false} />
</div>

<style>
	:global(body) {
		margin: 0;
		font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif;
		font-size: 13px;
	}

	.app-container {
		display: flex;
		flex-direction: column;
		height: 100vh;
		overflow: hidden;
	}

	/* Top horizontal search bar */
	.top-search-bar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: white;
		border-bottom: 1px solid #e5e5e5;
		flex-shrink: 0;
	}

	.search-bar-container {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.search-input-wrapper {
		display: flex;
		gap: 0.25rem;
	}

	.search-input-wrapper input {
		flex: 1;
		padding: 0.5rem 0.75rem;
		border: 1px solid #ddd;
		border-radius: 6px;
		font-size: 13px;
		background: #f9f9f9;
		transition: all 0.2s ease;
	}

	.search-input-wrapper input:focus {
		outline: none;
		border-color: #0066cc;
		background: white;
		box-shadow: 0 0 0 2px rgba(0, 102, 204, 0.1);
	}

	.search-input-wrapper input.searching {
		border-color: #0066cc;
		background: #f0f7ff;
	}

	.search-toggle-btn {
		padding: 0.5rem 0.75rem;
		background: #f0f7ff;
		color: #0066cc;
		border: 1px solid #0066cc;
		border-radius: 6px;
		cursor: pointer;
		font-size: 11px;
		transition: all 0.2s ease;
	}

	.search-toggle-btn:hover {
		background: #0066cc;
		color: white;
	}

	.search-options {
		display: flex;
		gap: 0.5rem;
		align-items: center;
	}

	.search-mode-toggle {
		display: flex;
		gap: 0.25rem;
	}

	.mode-btn {
		padding: 0.25rem 0.5rem;
		background: white;
		color: #666;
		border: 1px solid #ddd;
		border-radius: 4px;
		cursor: pointer;
		font-size: 11px;
		transition: all 0.2s ease;
	}

	.mode-btn:hover {
		background: #f0f0f0;
	}

	.mode-btn.active {
		background: #0066cc;
		color: white;
		border-color: #0066cc;
	}

	.vectorization-status {
		font-size: 10px;
		color: #666;
		padding: 0.25rem 0.5rem;
		background: #f0f0f0;
		border-radius: 4px;
	}

	.top-bar-actions {
		display: flex;
		gap: 0.25rem;
	}

	.icon-btn {
		padding: 0.5rem;
		background: #f9f9f9;
		color: #666;
		border: 1px solid #ddd;
		border-radius: 6px;
		cursor: pointer;
		font-size: 14px;
		transition: all 0.2s ease;
	}

	.icon-btn:hover {
		background: #f0f0f0;
		border-color: #bbb;
	}

	/* Main layout */
	.app-container :global(.main-layout) {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	.sidebar {
		width: 300px;
		border-right: 1px solid #e5e5e5;
		display: flex;
		flex-direction: column;
		background: #f9f9f9;
		flex-shrink: 0;
	}

	.sidebar-header {
		padding: 0.5rem 0.75rem;
		background: white;
		border-bottom: 1px solid #e5e5e5;
		flex-shrink: 0;
	}

	.sidebar-header h1 {
		margin: 0 0 0.25rem 0;
		font-size: 14px;
		color: #1a1a1a;
	}

	.database-info {
		font-size: 10px;
	}

	.status-ready {
		color: #00aa00;
		font-weight: 600;
	}

	.status-missing {
		color: #ff6600;
		font-weight: 600;
	}

	.conversation-count {
		padding: 0.5rem 0.75rem 0.25rem 0.75rem;
		font-size: 10px;
		color: #999;
		background: #f9f9f9;
	}

	.main-content {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
	}

	/* Compact mode */
	.app-container.compact {
		font-size: 11px;
	}

	.app-container.compact .sidebar {
		width: 250px;
	}

	.app-container.compact .sidebar-header {
		padding: 0.25rem 0.5rem;
	}

	.app-container.compact .sidebar-header h1 {
		font-size: 12px;
	}

	.app-container.compact .main-content {
		padding: 0.5rem;
	}

	.app-container.compact .message {
		padding: 0.5rem;
	}

	.app-container.compact .conversation-header h1 {
		font-size: 1.25rem;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		color: #666;
		text-align: center;
	}

	.empty-state h2 {
		margin: 0 0 0.5rem 0;
		font-size: 1.25rem;
	}

	.empty-state p {
		margin: 0 0 1rem 0;
		font-size: 0.875rem;
	}

	.empty-state pre {
		background: #f5f5f5;
		padding: 0.75rem;
		border-radius: 4px;
		font-size: 0.75rem;
		overflow-x: auto;
	}

	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 0.75rem;
		color: #666;
	}

	.spinner-large {
		width: 30px;
		height: 30px;
		border: 3px solid #e0e0e0;
		border-top-color: #0066cc;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.conversation-detail {
		max-width: 800px;
		margin: 0 auto;
	}

	.conversation-header {
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid #e5e5e5;
	}

	.conversation-header h1 {
		margin: 0 0 0.25rem 0;
		font-size: 1.5rem;
		color: #1a1a1a;
	}

	.conversation-meta {
		font-size: 0.75rem;
		color: #666;
	}

	.messages-container {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.message {
		padding: 0.75rem;
		background: white;
		border-radius: 6px;
		border: 1px solid #e5e5e5;
		transition: box-shadow 0.2s ease;
	}

	.message:hover {
		box-shadow: 0 2px 6px rgba(0, 0, 0, 0.08);
	}

	.message-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 0.5rem;
	}

	.message-role {
		font-weight: 600;
		color: #0066cc;
		text-transform: capitalize;
		font-size: 0.75rem;
	}

	.message-time {
		font-size: 0.65rem;
		color: #999;
	}

	.message-content {
		color: #333;
		line-height: 1.5;
		overflow-wrap: break-word;
		font-size: 0.875rem;
	}

	.message-content :global(p) {
		margin: 0.4rem 0;
	}

	.message-content :global(h1),
	.message-content :global(h2),
	.message-content :global(h3) {
		margin: 0.75rem 0 0.4rem 0;
		font-weight: 600;
	}

	.message-content :global(h1) {
		font-size: 1.4em;
	}

	.message-content :global(h2) {
		font-size: 1.2em;
	}

	.message-content :global(h3) {
		font-size: 1.1em;
	}

	.message-content :global(pre) {
		background: #1e1e1e;
		color: #d4d4d4;
		padding: 0.75rem;
		border-radius: 4px;
		overflow-x: auto;
		margin: 0.5rem 0;
		font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
		font-size: 0.85em;
	}

	.message-content :global(code) {
		background: #f4f4f4;
		padding: 0.15rem 0.3rem;
		border-radius: 3px;
		font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
		font-size: 0.85em;
		color: #c7254e;
	}

	.message-content :global(pre code) {
		background: transparent;
		padding: 0;
		color: inherit;
	}

	.message-content :global(strong) {
		font-weight: 600;
	}

	.message-content :global(em) {
		font-style: italic;
	}

	.message-content :global(a) {
		color: #0066cc;
		text-decoration: none;
	}

	.message-content :global(a:hover) {
		text-decoration: underline;
	}

	.message-content :global(ul),
	.message-content :global(ol) {
		margin: 0.4rem 0;
		padding-left: 1.25rem;
	}

	.message-content :global(li) {
		margin: 0.2rem 0;
	}

	/* KaTeX math styling */
	.message-content :global(.katex-display) {
		margin: 0.75rem 0;
		padding: 0.4rem 0;
		overflow-x: auto;
	}

	.message-content :global(.katex) {
		font-size: 1.05em;
		color: #333;
	}

	/* Match navigation controls */
	.match-navigation {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.5rem 0.75rem;
		background: #f0f7ff;
		border-radius: 6px;
		margin-bottom: 0.75rem;
		border: 1px solid #0066cc;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.match-info {
		font-weight: 600;
		color: #0066cc;
		font-size: 0.75rem;
	}

	.match-controls {
		display: flex;
		gap: 0.25rem;
	}

	.match-controls button {
		padding: 0.35rem 0.65rem;
		background: white;
		color: #0066cc;
		border: 1px solid #0066cc;
		border-radius: 4px;
		cursor: pointer;
		font-size: 0.75rem;
		transition: all 0.2s ease;
	}

	.match-controls button:hover:not(:disabled) {
		background: #0066cc;
		color: white;
	}

	.match-controls button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.keyboard-shortcut-hint {
		font-size: 0.65rem;
		color: #999;
		font-style: italic;
		margin-left: auto;
	}

	/* Focused message highlighting */
	.message.focused {
		border: 2px solid #0066cc;
		background: #f0f7ff;
		box-shadow: 0 3px 8px rgba(0, 102, 204, 0.15);
		animation: focus-pulse 0.3s ease-in-out;
	}

	@keyframes focus-pulse {
		0% {
			transform: scale(1);
		}
		50% {
			transform: scale(1.01);
		}
		100% {
			transform: scale(1);
		}
	}

	/* Search match highlighting */
	.message-content :global(.search-match) {
		background: #ffeb3b;
		padding: 0.1rem 0.2rem;
		border-radius: 2px;
		font-weight: 600;
		box-shadow: 0 1px 2px rgba(255, 235, 59, 0.3);
		animation: match-highlight 0.5s ease-in-out;
	}

	@keyframes match-highlight {
		0% {
			background: #ff9800;
		}
		100% {
			background: #ffeb3b;
		}
	}
</style>
