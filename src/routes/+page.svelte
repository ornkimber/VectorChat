<script lang="ts">
	import ConversationList from '$lib/components/ConversationList.svelte';
	import EnhancedSearchBar from '$lib/components/EnhancedSearchBar.svelte';
	import SearchResultsViewer from '$lib/components/SearchResultsViewer.svelte';
	import SearchFilters from '$lib/components/SearchFilters.svelte';
	import SearchGuide_ from '$lib/utils/SearchGuide.svelte';
	import { onMount } from 'svelte';
	import { api, type Conversation, type ConversationDetail, type SearchResult, type VectorizationStatus } from '$lib/services/tauri';
	import katex from 'katex';
	import { marked } from 'marked';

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
	let searchExpanded = false;

	// Search match focusing
	let currentMatches: number[] = [];
	let currentMatchIndex = 0;
	let currentSearchQuery = '';
	let focusedMessageId: string | null = null;
	let messagesWithMatches: string[] = []; // Messages that contain matches
	let currentMessageIndex = 0; // Which message we're focused on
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
		const { result, matches, searchQuery, searchMode: mode } = event;

		// Store match information and update global search mode
		currentMatches = matches;
		currentMatchIndex = 0;
		currentSearchQuery = searchQuery;
		searchMode = mode; // Update global search mode for highlighting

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
		messagesWithMatches = [];
		currentMessageIndex = 0;
		currentPage = 0;
		conversations = [];
		loadConversations();
	}

	function nextMatch() {
		if (messagesWithMatches.length === 0) return;
		currentMessageIndex = (currentMessageIndex + 1) % messagesWithMatches.length;
		focusedMessageId = messagesWithMatches[currentMessageIndex];
		scrollToFocusedMessage();
	}

	function previousMatch() {
		if (messagesWithMatches.length === 0) return;
		currentMessageIndex = (currentMessageIndex - 1 + messagesWithMatches.length) % messagesWithMatches.length;
		focusedMessageId = messagesWithMatches[currentMessageIndex];
		scrollToFocusedMessage();
	}

	function scrollToFocusedMessage() {
		if (!focusedMessageId) return;

		setTimeout(() => {
			const element = document.getElementById(`message-${focusedMessageId}`);
			if (element) {
				element.scrollIntoView({ behavior: 'smooth', block: 'center' });
			}
		}, 100);
	}

	async function selectConversation(id: string) {
		console.log('selectConversation called with id:', id);
		loadingDetail = true;
		try {
			selectedConversation = await api.getConversation(id);
			console.log('Conversation loaded:', selectedConversation?.conversation?.title);

			// Find which messages contain search matches
			if (currentSearchQuery && searchMode === 'keyword') {
				findMessagesWithMatches();
			}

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

	function findMessagesWithMatches() {
		if (!selectedConversation || !currentSearchQuery) return;

		messagesWithMatches = [];
		const regex = new RegExp(escapeRegex(currentSearchQuery), 'gi');

		for (const msg of selectedConversation.messages) {
			if (msg.content && regex.test(msg.content)) {
				messagesWithMatches.push(msg.id);
			}
		}

		// Set current message index to the focused message if it has matches
		if (focusedMessageId && messagesWithMatches.includes(focusedMessageId)) {
			currentMessageIndex = messagesWithMatches.indexOf(focusedMessageId);
		} else if (messagesWithMatches.length > 0) {
			currentMessageIndex = 0;
			focusedMessageId = messagesWithMatches[0];
		}
	}

	function renderMarkdown(content: string, highlightQuery: string = ''): string {
		if (!content) return '';

		// Clean up strange characters (ChatGPT citation markers, etc.)
		content = content
			// Remove citation markers and special Unicode characters
			.replace(/[\uE000-\uF8FF]/g, '') // Private Use Area
			.replace(/[\u200B-\u200D\uFEFF]/g, '') // Zero-width characters
			.replace(/[\uFFF0-\uFFFF]/g, '') // Specials
			.replace(/[\u0080-\u009F]/g, '') // Control characters
			.replace(/[\u2000-\u200F]/g, '') // Spaces (keep normal space)
			.replace(/[\u2028-\u202F]/g, '') // Line/paragraph separators
			.replace(/[]/g, '') // Specific bad chars if they slip through
			.replace(/[\uE010-\uE01F]/g, '') // More Private Use Area
			.replace(/[\uFE0E-\uFE0F]/g, '') // Variation selectors
			.replace(/[\u2600-\u26FF\u2700-\u27BF]/g, (match) => {
				// Keep common emoji but filter very obscure ones
				return match; // You can remove this entirely if you want to filter all emoji
			});

		// Check if this is PURE JSON (not just text with some brackets)
		const trimmed = content.trim();
		let isPureJSON = false;

		// More strict JSON detection
		if ((trimmed.startsWith('{') && trimmed.endsWith('}')) ||
		    (trimmed.startsWith('[') && trimmed.endsWith(']'))) {
			try {
				// Try to parse as JSON
				const parsed = JSON.parse(content);

				// Additional check: JSON should be primarily structured data
				// Not just text that happens to have brackets
				const jsonStringify = JSON.stringify(parsed);
				const lengthRatio = jsonStringify.length / content.length;

				// If parsed JSON is similar length to original, it's likely pure JSON
				// (not text with JSON-like content mixed in)
				if (lengthRatio > 0.8 && lengthRatio < 1.2) {
					isPureJSON = true;

					// Format with custom function that breaks long strings
					const formatJsonWithBreaks = (obj: any, indent = 0): string => {
						const spacer = '  '.repeat(indent);
						if (obj === null) return 'null';
						if (typeof obj === 'boolean') return obj.toString();
						if (typeof obj === 'number') return obj.toString();
						if (typeof obj === 'string') {
							// Break long strings at reasonable intervals
							const maxLineLength = 80;
							if (obj.length > maxLineLength) {
								const words = obj.split(' ');
								let lines = [];
								let currentLine = '';
								for (const word of words) {
									if ((currentLine + word).length > maxLineLength) {
										if (currentLine) lines.push(currentLine);
										currentLine = spacer + '    ' + word;
									} else {
										currentLine += (currentLine ? ' ' : '') + word;
									}
								}
								if (currentLine) lines.push(currentLine);
								return lines.join('\n');
							}
							return JSON.stringify(obj);
						}
						if (Array.isArray(obj)) {
							if (obj.length === 0) return '[]';
							const items = obj.map(item => formatJsonWithBreaks(item, indent + 1));
							return '[\n' + items.join(',\n') + '\n' + spacer + ']';
						}
						if (typeof obj === 'object') {
							const keys = Object.keys(obj);
							if (keys.length === 0) return '{}';
							const items = keys.map(key => {
								const value = formatJsonWithBreaks(obj[key], indent + 1);
								return spacer + '  ' + JSON.stringify(key) + ': ' + value;
							});
							return '{\n' + items.join(',\n') + '\n' + spacer + '}';
						}
						return '';
					};

					let formatted = formatJsonWithBreaks(parsed);

					// Escape HTML
					let html = formatted
						.replace(/&/g, '&amp;')
						.replace(/</g, '&lt;')
						.replace(/>/g, '&gt;');

					// Apply search highlighting if needed
					if (highlightQuery && searchMode === 'keyword') {
						const regex = new RegExp(`(${escapeRegex(highlightQuery)})`, 'gi');
						html = html.replace(regex, '<mark class="search-match">$1</mark>');
					}

					return `<pre><code class="language-json hljs">${html}</code></pre>`;
				}
			} catch (e) {
				// Not valid JSON, continue to normal markdown
				isPureJSON = false;
			}
		}
		const trimmed = content.trim();
		let isPureJSON = false;

		// More strict JSON detection
		if ((trimmed.startsWith('{') && trimmed.endsWith('}')) ||
		    (trimmed.startsWith('[') && trimmed.endsWith(']'))) {
			try {
				// Try to parse as JSON
				const parsed = JSON.parse(content);

				// Additional check: JSON should be primarily structured data
				// Not just text that happens to have brackets
				const jsonStringify = JSON.stringify(parsed);
				const lengthRatio = jsonStringify.length / content.length;

				// If parsed JSON is similar length to original, it's likely pure JSON
				// (not text with JSON-like content mixed in)
				if (lengthRatio > 0.8 && lengthRatio < 1.2) {
					isPureJSON = true;

					// Format with custom function that breaks long strings
					const formatJsonWithBreaks = (obj: any, indent = 0): string => {
						const spacer = '  '.repeat(indent);
						if (obj === null) return 'null';
						if (typeof obj === 'boolean') return obj.toString();
						if (typeof obj === 'number') return obj.toString();
						if (typeof obj === 'string') {
							// Break long strings at reasonable intervals
							const maxLineLength = 80;
							if (obj.length > maxLineLength) {
								const words = obj.split(' ');
								let lines = [];
								let currentLine = '';
								for (const word of words) {
									if ((currentLine + word).length > maxLineLength) {
										if (currentLine) lines.push(currentLine);
										currentLine = spacer + '    ' + word;
									} else {
										currentLine += (currentLine ? ' ' : '') + word;
									}
								}
								if (currentLine) lines.push(currentLine);
								return lines.join('\n');
							}
							return JSON.stringify(obj);
						}
						if (Array.isArray(obj)) {
							if (obj.length === 0) return '[]';
							const items = obj.map(item => formatJsonWithBreaks(item, indent + 1));
							return '[\n' + items.join(',\n') + '\n' + spacer + ']';
						}
						if (typeof obj === 'object') {
							const keys = Object.keys(obj);
							if (keys.length === 0) return '{}';
							const items = keys.map(key => {
								const value = formatJsonWithBreaks(obj[key], indent + 1);
								return spacer + '  ' + JSON.stringify(key) + ': ' + value;
							});
							return '{\n' + items.join(',\n') + '\n' + spacer + '}';
						}
						return '';
					};

					let formatted = formatJsonWithBreaks(parsed);

					// Escape HTML
					let html = formatted
						.replace(/&/g, '&amp;')
						.replace(/</g, '&lt;')
						.replace(/>/g, '&gt;');

					// Apply search highlighting if needed
					if (highlightQuery && searchMode === 'keyword') {
						const regex = new RegExp(`(${escapeRegex(highlightQuery)})`, 'gi');
						html = html.replace(regex, '<mark class="search-match">$1</mark>');
					}

					return `<pre><code class="language-json hljs">${html}</code></pre>`;
				}
			} catch (e) {
				// Not valid JSON, continue to normal markdown
				isPureJSON = false;
			}
		}

		// First, escape HTML to prevent XSS
		let html = content
			.replace(/&/g, '&amp;')
			.replace(/</g, '&lt;')
			.replace(/>/g, '&gt;');

		// Highlight search matches if provided (before markdown processing)
		if (highlightQuery && searchMode === 'keyword') {
			const regex = new RegExp(`(${escapeRegex(highlightQuery)})`, 'gi');
			html = html.replace(regex, '<mark class="search-match">$1</mark>');
		}

		// Use marked library for proper markdown parsing
		try {
			// Configure marked to be safe and handle various markdown features
			marked.setOptions({
				gfm: true, // GitHub Flavored Markdown
				breaks: true, // Convert line breaks to <br>
				headerIds: false, // Don't generate IDs for headers
				mangle: false // Don't mangle email addresses
			});

			html = marked.parse(html);
		} catch (e) {
			console.error('Markdown parsing error:', e);
			// Fallback to simple paragraph if markdown fails
			html = `<p>${html}</p>`;
		}

		return html;
	}

	function escapeRegex(string: string): string {
		return string.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	}

	function getMessageMatchInfo(msg: any, msgIndex: number) {
		if (!currentSearchQuery || searchMode !== 'keyword') {
			return { hasMatches: false, count: 0, currentMatch: 0 };
		}

		// Find all matches in this message
		const regex = new RegExp(escapeRegex(currentSearchQuery), 'gi');
		const matches = msg.content.match(regex);

		const matchCount = matches ? matches.length : 0;
		const isCurrentMessage = focusedMessageId === msg.id;

		return {
			hasMatches: matchCount > 0,
			count: matchCount,
			currentMatch: isCurrentMessage ? 1 : 0 // Highlight all matches if this is the current message
		};
	}
</script>

<div class="app-container">
	<aside class="sidebar">
		<header class="sidebar-header">
			<h1>ChatGPT Archive</h1>
			<div class="database-info">
				{#if databaseExists}
					<span class="status-ready">✓ Database ready</span>
				{:else}
					<span class="status-missing">⚠ Database not found</span>
				{/if}
			</div>
		</header>

		<!-- Search Toggle Button -->
		<button class="search-toggle-header" on:click={() => searchExpanded = !searchExpanded}>
			<span class="search-toggle-icon">{searchExpanded ? '▼' : '▶'}</span>
			<span class="search-toggle-text">{searchExpanded ? 'Hide Search' : 'Show Search'}</span>
		</button>

		<!-- Collapsible Search Section -->
		{#if searchExpanded}
			<div class="search-section">
				<EnhancedSearchBar
					bind:query
					bind:searchMode
					{vectorizationStatus}
					{loading}
					on:search={(e) => handleSearch(e)}
				/>

				<SearchFilters
					bind:includeToolMessages
					bind:includeSystemMessages
					bind:minMessageLength
					on:change={() => {
						// Re-run search with new filters if there's an active search
						if (isSearching && query.trim()) {
							handleSearch(new CustomEvent('search', { detail: { query, mode: searchMode } }));
						}
					}}
				/>

				<div class="search-actions">
					<button class="help-btn" on:click={() => showSearchGuide = true}>
						❓ Search Guide
					</button>
				</div>

				{#if isSearching && searchResults.length > 0}
					<SearchResultsViewer
						results={searchResults}
						{searchMode}
						searchQuery={query}
						on:select={(e) => selectSearchResult(e.detail)}
					/>
				{/if}
			</div>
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
					{#if messagesWithMatches.length > 0}
						<div class="match-navigation">
							<span class="match-info">
								Message {currentMessageIndex + 1} of {messagesWithMatches.length} with matches
							</span>
							<div class="match-controls">
								<button on:click={previousMatch} disabled={messagesWithMatches.length === 0}>
									⬅️ Previous
								</button>
								<button on:click={nextMatch} disabled={messagesWithMatches.length === 0}>
									Next ➡️
								</button>
							</div>
							<span class="keyboard-shortcut-hint">
								F3 to navigate • Shift+F3 for reverse
							</span>
						</div>
					{/if}

					{#each selectedConversation.messages as msg, index}
						{@const showToolMessages = includeToolMessages || msg.author_role !== 'tool'}
						{@const showSystemMessages = includeSystemMessages || msg.author_role !== 'system'}
						{#if msg.content.trim() !== '' && showToolMessages && showSystemMessages}
							{@const matchInfo = getMessageMatchInfo(msg, index)}
							<div class="message {focusedMessageId === msg.id ? 'focused' : ''} {matchInfo.hasMatches ? 'has-matches' : ''}" style="margin-left: {msg.depth * 20}px" id="message-{msg.id}">
								<div class="message-header">
									<span class="message-role">{msg.author_role}</span>
									<span class="message-time">
										{new Date(msg.create_time * 1000).toLocaleString()}
									</span>
									{#if matchInfo.hasMatches}
										<span class="match-badge">{matchInfo.count} match{matchInfo.count > 1 ? 'es' : ''}</span>
									{/if}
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
		height: 100vh;
		overflow: hidden;
	}

	.sidebar {
		width: 320px;
		border-right: 1px solid #e5e5e5;
		display: flex;
		flex-direction: column;
		background: #f9f9f9;
	}

	.sidebar-header {
		padding: 1rem;
		background: white;
		border-bottom: 1px solid #e5e5e5;
	}

	.sidebar-header h1 {
		margin: 0 0 0.75rem 0;
		font-size: 1.25rem;
		color: #1a1a1a;
	}

	.database-info {
		font-size: 0.75rem;
	}

	/* Search toggle header */
	.search-toggle-header {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		background: white;
		border: none;
		border-bottom: 1px solid #e5e5e5;
		cursor: pointer;
		padding: 0.6rem 0.75rem;
		transition: background 0.2s ease;
	}

	.search-toggle-header:hover {
		background: #f9f9f9;
	}

	.search-toggle-icon {
		font-size: 0.7rem;
		color: #666;
		transition: transform 0.2s ease;
	}

	.search-toggle-text {
		font-weight: 600;
		color: #333;
		font-size: 0.8rem;
	}

	/* Collapsible search section */
	.search-section {
		background: #f9f9f9;
		border-bottom: 1px solid #e5e5e5;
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
		padding: 0.5rem 0.75rem;
		font-size: 0.7rem;
		color: #999;
		background: #f9f9f9;
		border-bottom: 1px solid #e5e5e5;
	}

	.main-content {
		flex: 1;
		overflow-y: auto;
		padding: 2rem;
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
		font-size: 1.5rem;
	}

	.empty-state p {
		margin: 0 0 1rem 0;
		font-size: 1rem;
	}

	.empty-state pre {
		background: #f5f5f5;
		padding: 1rem;
		border-radius: 4px;
		font-size: 0.875rem;
		overflow-x: auto;
	}

	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 1rem;
		color: #666;
	}

	.spinner-large {
		width: 40px;
		height: 40px;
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
		max-width: 900px;
		margin: 0 auto;
	}

	.conversation-header {
		margin-bottom: 2rem;
		padding-bottom: 1rem;
		border-bottom: 1px solid #e5e5e5;
	}

	.conversation-header h1 {
		margin: 0 0 0.5rem 0;
		font-size: 2rem;
		color: #1a1a1a;
	}

	.conversation-meta {
		font-size: 0.875rem;
		color: #666;
	}

	.messages-container {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	.message {
		padding: 1rem;
		background: white;
		border-radius: 8px;
		border: 1px solid #e5e5e5;
		transition: box-shadow 0.2s ease;
	}

	.message:hover {
		box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
	}

	.message-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 0.75rem;
	}

	.message-role {
		font-weight: 600;
		color: #0066cc;
		text-transform: capitalize;
	}

	.message-time {
		font-size: 0.75rem;
		color: #999;
	}

	.message-content {
		color: #333;
		line-height: 1.6;
		overflow-wrap: break-word;
	}

	.message-content :global(p) {
		margin: 0.5rem 0;
	}

	.message-content :global(h1),
	.message-content :global(h2),
	.message-content :global(h3) {
		margin: 1rem 0 0.5rem 0;
		font-weight: 600;
	}

	.message-content :global(h1) {
		font-size: 1.5em;
	}

	.message-content :global(h2) {
		font-size: 1.25em;
	}

	.message-content :global(h3) {
		font-size: 1.1em;
	}

	.message-content :global(pre) {
		background: #0d1117;
		color: #c9d1d9;
		padding: 1rem;
		border-radius: 6px;
		overflow-x: hidden; /* Hide horizontal scrollbar */
		margin: 0.75rem 0;
		font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
		font-size: 0.85em;
		border: 1px solid #30363d;
		white-space: pre-wrap; /* Preserve whitespace but allow wrapping */
		word-break: break-all; /* Aggressive word breaking */
		overflow-wrap: anywhere; /* Break anywhere, even mid-word */
		max-width: 100%; /* Force wrapping */
	}

	.message-content :global(code) {
		background: #f4f4f4;
		padding: 0.2rem 0.4rem;
		border-radius: 3px;
		font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
		font-size: 0.9em;
		color: #c7254e;
	}

	.message-content :global(pre code) {
		background: transparent;
		padding: 0;
		color: inherit;
		font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
		white-space: pre; /* Ensure code blocks preserve formatting */
	}

	/* JSON and code syntax highlighting */
	.message-content :global(.hljs) {
		background: transparent;
		color: #c9d1d9;
	}

	.message-content :global(.language-json) {
		color: #c9d1d9;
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
		margin: 0.5rem 0;
		padding-left: 1.5rem;
	}

	.message-content :global(li) {
		margin: 0.25rem 0;
	}

	/* KaTeX math styling */
	.message-content :global(.katex-display) {
		margin: 1rem 0;
		padding: 0.5rem 0;
		overflow-x: auto;
	}

	.message-content :global(.katex) {
		font-size: 1.1em;
		color: #333;
	}

	/* Enhanced search styling */
	.search-actions {
		padding: 0.5rem 0.75rem;
		display: flex;
		gap: 0.5rem;
	}

	.help-btn {
		padding: 0.4rem 0.75rem;
		background: #f0f7ff;
		color: #0066cc;
		border: 1px solid #0066cc;
		border-radius: 4px;
		cursor: pointer;
		font-size: 0.75rem;
		transition: all 0.2s ease;
	}

	.help-btn:hover {
		background: #0066cc;
		color: white;
	}

	/* Match navigation controls - floating */
	.match-navigation {
		position: fixed;
		bottom: 2rem;
		right: 2rem;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1rem;
		background: white;
		border-radius: 50px;
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
		border: 2px solid #0066cc;
		z-index: 1000;
		animation: slide-in 0.3s ease-out;
	}

	@keyframes slide-in {
		from {
			transform: translateY(20px);
			opacity: 0;
		}
		to {
			transform: translateY(0);
			opacity: 1;
		}
	}

	.match-info {
		font-weight: 600;
		color: #0066cc;
		font-size: 0.8rem;
		padding-right: 0.5rem;
		border-right: 1px solid #ddd;
	}

	.match-controls {
		display: flex;
		gap: 0.5rem;
	}

	.match-controls button {
		padding: 0.5rem 0.75rem;
		background: #0066cc;
		color: white;
		border: none;
		border-radius: 20px;
		cursor: pointer;
		font-size: 0.8rem;
		font-weight: 600;
		transition: all 0.2s ease;
		white-space: nowrap;
	}

	.match-controls button:hover:not(:disabled) {
		background: #0052a3;
		transform: scale(1.05);
	}

	.match-controls button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
		background: #ccc;
	}

	.keyboard-shortcut-hint {
		display: none;
	}

	/* Search match highlighting */

	/* Focused message highlighting */
	.message.focused {
		border: 2px solid #0066cc;
		background: #f0f7ff;
		box-shadow: 0 4px 12px rgba(0, 102, 204, 0.2);
		animation: focus-pulse 0.3s ease-in-out;
	}

	.message.has-matches {
		border-left: 3px solid #ffeb3b;
	}

	@keyframes focus-pulse {
		0% {
			transform: scale(1);
		}
		50% {
			transform: scale(1.02);
		}
		100% {
			transform: scale(1);
		}
	}

	/* Match badge in message header */
	.match-badge {
		font-size: 0.7rem;
		background: #ffeb3b;
		color: #333;
		padding: 0.15rem 0.4rem;
		border-radius: 10px;
		font-weight: 600;
		margin-left: auto;
	}

	/* Search match highlighting - all matches get same styling */
	.message-content :global(.search-match) {
		background: #ffeb3b;
		padding: 0.1rem 0.3rem;
		border-radius: 3px;
		font-weight: 600;
		box-shadow: 0 1px 3px rgba(255, 235, 59, 0.3);
	}

	/* Current message gets extra highlight via focused class */
	.message.focused :global(.search-match) {
		background: #ffc107;
		box-shadow: 0 2px 6px rgba(255, 193, 7, 0.6);
		font-weight: 700;
	}
</style>
