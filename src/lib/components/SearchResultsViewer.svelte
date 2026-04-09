<script lang="ts">
	import type { SearchResult } from '$lib/services/tauri';
	import { createEventDispatcher } from 'svelte';

	export let results: SearchResult[] = [];
	export let searchMode: 'keyword' | 'semantic' = 'keyword';
	export let searchQuery = '';
	export let loading = false;

	const dispatch = createEventDispatcher();

	// Store match positions for each result
	let matchPositions = new Map<string, number[]>();

	$: sortedResults = [...results].sort((a, b) => b.rank - a.rank);

	function getRelevanceInfo(result: SearchResult) {
		if (searchMode === 'semantic') {
			// Convert similarity score to percentage
			const relevance = Math.min(100, Math.max(0, result.rank * 100));
			return {
				score: relevance,
				label: `${Math.round(relevance)}% match`,
				color: getScoreColor(relevance)
			};
		} else {
			// Keyword search uses different ranking
			return {
				score: 100,
				label: 'Keyword match',
				color: '#00aa00'
			};
		}
	}

	function getScoreColor(score: number) {
		if (score >= 80) return '#00aa00';      // High confidence
		if (score >= 60) return '#669900';      // Medium-high
		if (score >= 40) return '#cc6600';      // Medium
		return '#cc0000';                       // Low confidence
	}

	function highlightMatches(content: string) {
		if (searchMode === 'keyword' && searchQuery) {
			// Highlight exact keyword matches
			const regex = new RegExp(`(${escapeRegex(searchQuery)})`, 'gi');
			return content.replace(regex, '<mark>$1</mark>');
		} else {
			// For semantic search, just show the content
			// Could potentially highlight most relevant sentences
			return content;
		}
	}

	function escapeRegex(string: string) {
		return string.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	}

	function getRelevantContext(content: string, maxLength = 300) {
		if (content.length <= maxLength) return content;

		if (searchMode === 'keyword' && searchQuery) {
			// Find the keyword and show context around it
			const index = content.toLowerCase().indexOf(searchQuery.toLowerCase());
			if (index !== -1) {
				const start = Math.max(0, index - 100);
				const end = Math.min(content.length, index + searchQuery.length + 100);
				let context = content.substring(start, end);
				if (start > 0) context = '...' + context;
				if (end < content.length) context = context + '...';
				return context;
			}
		}

		// For semantic search or no keyword found, show beginning
		return content.substring(0, maxLength) + '...';
	}

	function selectResult(result: SearchResult) {
		// Find match positions for this result
		const matches = findMatchPositions(result.content, searchQuery);

		dispatch('select', {
			result,
			matches,
			searchQuery,
			searchMode
		});
	}

	function findMatchPositions(content: string, query: string): number[] {
		if (searchMode !== 'keyword' || !query) return [];

		const positions: number[] = [];
		const regex = new RegExp(escapeRegex(query), 'gi');
		let match;

		while ((match = regex.exec(content)) !== null) {
			positions.push(match.index);
		}

		return positions;
	}
</script>

<div class="search-results-viewer">
	<div class="results-header">
		<h3>Search Results ({results.length})</h3>
		<div class="search-mode-indicator">
			{searchMode === 'semantic' ? '🧠 Semantic' : '🔍 Keyword'}
		</div>
	</div>

	{#if loading}
		<div class="loading-results">
			<div class="spinner"></div>
			<span>Searching...</span>
		</div>
	{:else if results.length === 0}
		<div class="no-results">
			<p>No results found for your search.</p>
			{#if searchMode === 'semantic'}
				<p class="tip">💡 Try different keywords or switch to keyword search for exact matches.</p>
			{:else}
				<p class="tip">💡 Try semantic search to find similar meanings, or use different keywords.</p>
			{/if}
		</div>
	{:else}
		<div class="results-list">
			{#each sortedResults as result, index}
				{@const relevance = getRelevanceInfo(result)}
				<div
					class="result-item"
					on:click={() => selectResult(result)}
					style="--relevance-color: {relevance.color}"
				>
					<div class="result-header">
						<div class="result-title">
							<span class="result-number">{index + 1}.</span>
							<strong>{result.conversation_title}</strong>
						</div>
						<div class="result-meta">
							<span class="relevance-badge" style="background: {relevance.color}">
								{relevance.label}
							</span>
							<span class="result-role">{result.author_role}</span>
						</div>
					</div>

					<div class="result-content">
						<div class="content-preview">
							{@html highlightMatches(getRelevantContext(result.content))}
						</div>
					</div>

					<div class="result-footer">
						{#if searchMode === 'semantic'}
							<span class="semantic-hint">
								🧠 Found by semantic similarity
							</span>
						{:else}
							<span class="keyword-hint">
								🔍 Keyword match found
							</span>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>

<style>
	.search-results-viewer {
		background: white;
		border-radius: 8px;
		overflow: hidden;
	}

	.results-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 1rem;
		background: #f9f9f9;
		border-bottom: 1px solid #e5e5e5;
	}

	.results-header h3 {
		margin: 0;
		font-size: 1rem;
		color: #1a1a1a;
	}

	.search-mode-indicator {
		font-size: 0.875rem;
		padding: 0.25rem 0.75rem;
		background: white;
		border-radius: 20px;
		border: 1px solid #e5e5e5;
	}

	.loading-results {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 3rem;
		gap: 1rem;
		color: #666;
	}

	.spinner {
		width: 30px;
		height: 30px;
		border: 3px solid #e0e0e0;
		border-top-color: #0066cc;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.no-results {
		padding: 2rem;
		text-align: center;
		color: #666;
	}

	.no-results p {
		margin: 0.5rem 0;
	}

	.tip {
		font-size: 0.875rem;
		color: #999;
		font-style: italic;
	}

	.results-list {
		max-height: 600px;
		overflow-y: auto;
	}

	.result-item {
		padding: 1rem;
		border-bottom: 1px solid #f0f0f0;
		cursor: pointer;
		transition: all 0.2s ease;
		border-left: 3px solid transparent;
	}

	.result-item:hover {
		background: #fafafa;
		border-left-color: var(--relevance-color);
	}

	.result-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		margin-bottom: 0.75rem;
	}

	.result-title {
		flex: 1;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.result-number {
		color: #999;
		font-size: 0.875rem;
	}

	.result-meta {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.relevance-badge {
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		color: white;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.result-role {
		padding: 0.25rem 0.5rem;
		background: #f0f0f0;
		border-radius: 4px;
		font-size: 0.75rem;
		color: #666;
		text-transform: capitalize;
	}

	.content-preview {
		background: #f9f9f9;
		padding: 0.75rem;
		border-radius: 6px;
		font-size: 0.875rem;
		line-height: 1.5;
		color: #333;
		overflow-wrap: break-word;
	}

	.content-preview :global(mark) {
		background: #ffeb3b;
		padding: 0.1rem 0.2rem;
		border-radius: 2px;
		font-weight: 600;
	}

	.result-footer {
		margin-top: 0.5rem;
		font-size: 0.75rem;
		color: #999;
	}

	.semantic-hint, .keyword-hint {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
	}

	.semantic-hint {
		color: #9c27b0;
	}

	.keyword-hint {
		color: #0066cc;
	}
</style>