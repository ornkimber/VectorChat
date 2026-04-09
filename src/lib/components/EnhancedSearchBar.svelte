<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import type { VectorizationStatus } from '$lib/services/tauri';

	export let query = '';
	export let searchMode: 'keyword' | 'semantic' = 'keyword';
	export let vectorizationStatus: VectorizationStatus | null = null;
	export let loading = false;

	const dispatch = createEventDispatcher();

	function handleSearch() {
		dispatch('search', { query, mode: searchMode });
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			handleSearch();
		}
	}

	function toggleMode() {
		searchMode = searchMode === 'keyword' ? 'semantic' : 'keyword';
	}

	function getModeInfo() {
		if (searchMode === 'semantic') {
			return {
				icon: '🧠',
				name: 'Semantic Search',
				description: 'Find similar meanings, not exact words',
				available: vectorizationStatus?.has_vectors && vectorizationStatus.vectorized_messages > 0,
				vectorizedPercent: vectorizationStatus
					? Math.round((vectorizationStatus.vectorized_messages / vectorizationStatus.total_messages) * 100)
					: 0
			};
		} else {
			return {
				icon: '🔍',
				name: 'Keyword Search',
				description: 'Find exact word matches',
				available: true,
				vectorizedPercent: 100
			};
		}
	}

	$: modeInfo = getModeInfo();
</script>

<div class="enhanced-search-container">
	<div class="search-mode-header">
		<div class="mode-toggle">
			<button
				class="mode-toggle-btn {searchMode === 'keyword' ? 'active' : ''}"
				on:click={toggleMode}
				disabled={loading}
			>
				<span class="mode-icon">🔍</span>
				<span class="mode-text">Keyword</span>
			</button>
			<button
				class="mode-toggle-btn {searchMode === 'semantic' ? 'active' : ''}"
				on:click={toggleMode}
				disabled={loading}
			>
				<span class="mode-icon">🧠</span>
				<span class="mode-text">Semantic</span>
			</button>
		</div>
	</div>

	<div class="search-description">
		{modeInfo.description}
		{#if searchMode === 'semantic' && modeInfo.available}
			<span class="vectorization-info">
				• {modeInfo.vectorizedPercent}% of messages vectorized
			</span>
		{/if}
	</div>

	<div class="search-input-container">
		<input
			type="text"
			bind:value={query}
			placeholder={searchMode === 'semantic'
				? "Describe what you're looking for... (e.g., 'rust memory management tips')"
				: "Search your conversations..."}
			on:keydown={handleKeydown}
			disabled={loading}
			class="search-input"
		/>
		<button
			on:click={handleSearch}
			disabled={loading || !query.trim()}
			class="search-button"
		>
			{loading ? '⏳' : modeInfo.icon}
		</button>
	</div>

	{#if searchMode === 'semantic' && !modeInfo.available}
		<div class="semantic-unavailable">
			⚠️ Semantic search requires vectorized messages. Please run the vectorizer first.
		</div>
	{/if}
</div>

<style>
	.enhanced-search-container {
		padding: 1rem;
		background: white;
		border-bottom: 1px solid #e5e5e5;
	}

	.search-mode-header {
		margin-bottom: 0.5rem;
	}

	.mode-toggle {
		display: flex;
		gap: 0.5rem;
		background: #f5f5f5;
		padding: 0.25rem;
		border-radius: 8px;
		width: fit-content;
	}

	.mode-toggle-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		border: none;
		background: transparent;
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.2s ease;
		font-size: 0.875rem;
		font-weight: 500;
		color: #666;
	}

	.mode-toggle-btn:hover:not(:disabled) {
		background: rgba(0, 102, 204, 0.1);
	}

	.mode-toggle-btn.active {
		background: white;
		color: #0066cc;
		box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
	}

	.mode-toggle-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.mode-icon {
		font-size: 1rem;
	}

	.search-description {
		font-size: 0.75rem;
		color: #666;
		margin-bottom: 0.75rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.vectorization-info {
		color: #00aa00;
		font-weight: 600;
	}

	.search-input-container {
		display: flex;
		gap: 0.5rem;
		align-items: center;
	}

	.search-input {
		flex: 1;
		padding: 0.75rem 1rem;
		border: 1px solid #ddd;
		border-radius: 8px;
		font-size: 0.9rem;
		transition: border-color 0.2s ease;
	}

	.search-input:focus {
		outline: none;
		border-color: #0066cc;
	}

	.search-input:disabled {
		background: #f9f9f9;
		color: #999;
	}

	.search-button {
		padding: 0.75rem 1.25rem;
		background: #0066cc;
		color: white;
		border: none;
		border-radius: 8px;
		cursor: pointer;
		font-size: 1rem;
		transition: background 0.2s ease;
		min-width: 50px;
	}

	.search-button:hover:not(:disabled) {
		background: #0052a3;
	}

	.search-button:disabled {
		background: #ccc;
		cursor: not-allowed;
	}

	.semantic-unavailable {
		margin-top: 0.75rem;
		padding: 0.5rem;
		background: #fff3cd;
		border: 1px solid #ffc107;
		border-radius: 6px;
		font-size: 0.75rem;
		color: #856404;
	}
</style>