<script lang="ts">
	interface Props {
		onsearch?: (detail: { query: string }) => void;
	}

	let { onsearch }: Props = $props();
	let searchQuery = $state('');
	let debounceTimer: ReturnType<typeof setTimeout>;

	function handleInput() {
		clearTimeout(debounceTimer);
		debounceTimer = setTimeout(() => {
			onsearch?.({ query: searchQuery });
		}, 300);
	}

	function clearSearch() {
		searchQuery = '';
		onsearch?.({ query: '' });
	}
</script>

<div class="search-bar">
	<div class="search-input-wrapper">
		<input
			type="text"
			bind:value={searchQuery}
			on:input={handleInput}
			placeholder="Search conversations..."
			class="search-input"
		/>
		{#if searchQuery}
			<button
				on:click={clearSearch}
				class="clear-button"
				aria-label="Clear search"
			>×</button>
		{/if}
	</div>
	<div class="search-hints">
		<span class="hint">Search tips: "exact phrase" -exclude AND/OR</span>
	</div>
</div>

<style>
	.search-bar {
		padding: 1rem;
		background: white;
		border-bottom: 1px solid #e5e5e5;
	}

	.search-input-wrapper {
		position: relative;
		margin-bottom: 0.5rem;
	}

	.search-input {
		width: 100%;
		padding: 0.75rem 2.5rem 0.75rem 1rem;
		border: 1px solid #d0d0d0;
		border-radius: 8px;
		font-size: 0.875rem;
		transition: all 0.2s ease;
	}

	.search-input:focus {
		outline: none;
		border-color: #0066cc;
		box-shadow: 0 0 0 3px rgba(0, 102, 204, 0.1);
	}

	.clear-button {
		position: absolute;
		right: 0.5rem;
		top: 50%;
		transform: translateY(-50%);
		background: none;
		border: none;
		font-size: 1.5rem;
		line-height: 1;
		color: #999;
		cursor: pointer;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		transition: color 0.2s ease;
	}

	.clear-button:hover {
		color: #666;
		background: #f0f0f0;
	}

	.search-hints {
		font-size: 0.75rem;
		color: #999;
	}

	.hint {
		display: block;
	}
</style>
