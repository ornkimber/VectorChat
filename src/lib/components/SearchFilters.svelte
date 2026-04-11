<script lang="ts">
	import { createEventDispatcher } from 'svelte';

	export let includeToolMessages = false;
	export let includeSystemMessages = false;
	export let minMessageLength = 0;
	export let filtersExpanded = false;

	const dispatch = createEventDispatcher();

	const filterPresets = {
		conversation: {
			name: '🗣️ Conversation Only',
			description: 'Hide tool/system messages, focus on chat',
			settings: { includeToolMessages: false, includeSystemMessages: false, minMessageLength: 50 }
		},
		technical: {
			name: '🛠️ Include Tools',
			description: 'Show code execution, commands, technical output',
			settings: { includeToolMessages: true, includeSystemMessages: false, minMessageLength: 0 }
		},
		comprehensive: {
			name: '📚 Everything',
			description: 'All messages including system and tools',
			settings: { includeToolMessages: true, includeSystemMessages: true, minMessageLength: 0 }
		},
		quality: {
			name: '✨ Quality Focus',
			description: 'Substantive messages only (100+ chars)',
			settings: { includeToolMessages: false, includeSystemMessages: false, minMessageLength: 100 }
		}
	};

	function applyPreset(preset: 'conversation' | 'technical' | 'comprehensive' | 'quality') {
		const settings = filterPresets[preset].settings;
		includeToolMessages = settings.includeToolMessages;
		includeSystemMessages = settings.includeSystemMessages;
		minMessageLength = settings.minMessageLength;
		dispatch('change', { includeToolMessages, includeSystemMessages, minMessageLength });
	}

	function toggleFilters() {
		filtersExpanded = !filtersExpanded;
	}

	function handleFilterChange() {
		dispatch('change', { includeToolMessages, includeSystemMessages, minMessageLength });
	}

	function getMessageTypeInfo() {
		if (includeToolMessages && includeSystemMessages) {
			return 'Showing all message types';
		} else if (includeToolMessages) {
			return 'Hiding system messages, showing tools';
		} else if (includeSystemMessages) {
			return 'Hiding tool messages, showing system';
		} else {
			return 'Conversation only (no tools/system)';
		}
	}

	$: filterInfo = getMessageTypeInfo();
	$: activePreset = Object.entries(filterPresets).find(([_, preset]) =>
		preset.settings.includeToolMessages === includeToolMessages &&
		preset.settings.includeSystemMessages === includeSystemMessages &&
		preset.settings.minMessageLength === minMessageLength
	)?.[0] || 'custom';
</script>

<div class="search-filters">
	<div class="filters-header">
		<button class="filters-toggle" on:click={toggleFilters}>
			<span class="toggle-icon">{filtersExpanded ? '▼' : '▶'}</span>
			<span class="toggle-text">Filters</span>
			<span class="filter-status">{filterInfo}</span>
		</button>
	</div>

	{#if filtersExpanded}
		<div class="filters-content">
			<div class="filter-presets">
				<h4>Quick Presets</h4>
				<div class="preset-buttons">
					{#each Object.entries(filterPresets) as [key, preset]}
						<button
							class="preset-btn {activePreset === key ? 'active' : ''}"
							on:click={() => applyPreset(key as 'conversation' | 'technical' | 'comprehensive' | 'quality')}
						>
							<div class="preset-name">{preset.name}</div>
							<div class="preset-desc">{preset.description}</div>
						</button>
					{/each}
				</div>
			</div>

			<div class="custom-filters">
				<h4>Custom Filters</h4>

				<div class="filter-group">
					<label class="filter-label">
						<input
							type="checkbox"
							bind:checked={includeToolMessages}
							on:change={handleFilterChange}
						/>
						<span>Include tool messages</span>
					</label>
					<small>Code execution, commands, JSON outputs</small>
				</div>

				<div class="filter-group">
					<label class="filter-label">
						<input
							type="checkbox"
							bind:checked={includeSystemMessages}
							on:change={handleFilterChange}
						/>
						<span>Include system messages</span>
					</label>
					<small>System notifications, errors, status updates</small>
				</div>

				<div class="filter-group">
					<label class="filter-label">
						Minimum message length:
						<input
							type="number"
							bind:value={minMessageLength}
							on:change={handleFilterChange}
							min="0"
							max="1000"
							step="50"
							class="length-input"
						/>
						<span>characters</span>
					</label>
					<small>Filter out short/noise messages</small>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.search-filters {
		background: white;
		border-radius: 6px;
		margin-bottom: 0.5rem;
		overflow: hidden;
		border: 1px solid #e5e5e5;
	}

	.filters-header {
		padding: 0.5rem 0.75rem;
		background: #f9f9f9;
		border-bottom: 1px solid #e5e5e5;
	}

	.filters-toggle {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		background: none;
		border: none;
		cursor: pointer;
		padding: 0.5rem;
		border-radius: 6px;
		transition: background 0.2s ease;
	}

	.filters-toggle:hover {
		background: rgba(0, 102, 204, 0.05);
	}

	.toggle-icon {
		font-size: 0.75rem;
		color: #666;
		transition: transform 0.2s ease;
	}

	.toggle-text {
		font-weight: 600;
		color: #333;
		flex: 1;
		text-align: left;
	}

	.filter-status {
		font-size: 0.75rem;
		color: #666;
	}

	.filters-content {
		padding: 1rem;
	}

	.filter-presets {
		margin-bottom: 1.5rem;
	}

	.filter-presets h4 {
		margin: 0 0 0.75rem 0;
		font-size: 0.875rem;
		color: #666;
		text-transform: uppercase;
		letter-spacing: 0.5px;
	}

	.preset-buttons {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.5rem;
	}

	.preset-btn {
		padding: 0.5rem;
		border: 1px solid #e5e5e5;
		border-radius: 6px;
		background: white;
		cursor: pointer;
		transition: all 0.2s ease;
		text-align: left;
	}

	.preset-btn:hover {
		border-color: #0066cc;
		background: #f0f7ff;
	}

	.preset-btn.active {
		border-color: #0066cc;
		background: #f0f7ff;
	}

	.preset-name {
		font-weight: 600;
		color: #333;
		margin-bottom: 0.2rem;
		font-size: 0.8rem;
	}

	.preset-desc {
		font-size: 0.65rem;
		color: #666;
		line-height: 1.2;
	}

	.custom-filters h4 {
		margin: 0 0 0.75rem 0;
		font-size: 0.875rem;
		color: #666;
		text-transform: uppercase;
		letter-spacing: 0.5px;
		border-top: 1px solid #e5e5e5;
		padding-top: 1rem;
	}

	.filter-group {
		margin-bottom: 1rem;
		padding: 0.75rem;
		background: #fafafa;
		border-radius: 6px;
		border: 1px solid #f0f0f0;
	}

	.filter-label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-weight: 500;
		color: #333;
		margin-bottom: 0.25rem;
		cursor: pointer;
	}

	.filter-label input[type="checkbox"] {
		cursor: pointer;
	}

	.filter-group small {
		display: block;
		margin-left: 1.5rem;
		color: #999;
		font-size: 0.75rem;
		line-height: 1.3;
	}

	.length-input {
		width: 80px;
		padding: 0.25rem 0.5rem;
		border: 1px solid #ddd;
		border-radius: 4px;
		font-size: 0.875rem;
		text-align: center;
	}

	.length-input:focus {
		outline: none;
		border-color: #0066cc;
	}
</style>