<!-- Search Guide Modal -->
<script lang="ts">
	import { createEventDispatcher } from 'svelte';

	export let show = false;
	const dispatch = createEventDispatcher();

	const examples = {
		keyword: [
			{
				query: "async await",
				reason: "Looking for exact technical terms",
				results: "Messages with 'async await' pattern"
			},
			{
				query: "specific function name",
				reason: "Searching for exact code/API references",
				results: "Messages mentioning that exact function"
			}
		],
		semantic: [
			{
				query: "performance optimization",
				reason: "Want related concepts, not exact words",
				results: "Speed, caching, efficiency, optimization"
			},
			{
				query: "debugging memory issues",
				reason: "Don't know the exact terminology",
				results: "Memory leaks, valgrind, profiling, tools"
			}
		]
	};

	function close() {
		dispatch('close');
	}
</script>

{#if show}
	<div class="modal-overlay" on:click={close}>
		<div class="modal-content" on:click|stopPropagation>
			<div class="modal-header">
				<h2>🔍 Search Guide</h2>
				<button class="close-btn" on:click={close}>✕</button>
			</div>

			<div class="modal-body">
				<div class="search-type-comparison">
					<div class="search-type keyword">
						<h3>🔍 Keyword Search</h3>
						<p>Find <strong>exact word matches</strong> in your conversations</p>

						<div class="when-to-use">
							<h4>✨ Best for:</h4>
							<ul>
								<li>Specific technical terms (e.g., "async", "Promise")</li>
								<li>Exact code snippets or function names</li>
								<li>Quotes or specific phrases you remember</li>
								<li>Quick, precise searches</li>
							</ul>
						</div>

						<div class="examples">
							<h4>💡 Examples:</h4>
							{#each examples.keyword as example}
								<div class="example">
									<strong>"{example.query}"</strong>
									<p>→ {example.reason}</p>
									<small>Results: {example.results}</small>
								</div>
							{/each}
						</div>
					</div>

					<div class="search-type semantic">
						<h3>🧠 Semantic Search</h3>
						<p>Find <strong>similar meanings</strong>, even without exact words</p>

						<div class="when-to-use">
							<h4>✨ Best for:</h4>
							<ul>
								<li>Concept-based searches (e.g., "performance tips")</li>
								<li>When you don't remember exact terms</li>
								<li>Finding related concepts & synonyms</li>
								<li>Exploring topics comprehensively</li>
							</ul>
						</div>

						<div class="examples">
							<h4>💡 Examples:</h4>
							{#each examples.semantic as example}
								<div class="example">
									<strong>"{example.query}"</strong>
									<p>→ {example.reason}</p>
									<small>Results: {example.results}</small>
								</div>
							{/each}
						</div>

						<div class="requirements">
							<h4>⚠️ Requirements:</h4>
							<p>Requires vectorized messages (run the vectorizer first)</p>
						</div>
					</div>
				</div>

				<div class="comparison-table">
					<h3>📊 Quick Comparison</h3>
					<table>
						<thead>
							<tr>
								<th>Feature</th>
								<th>🔍 Keyword</th>
								<th>🧠 Semantic</th>
							</tr>
						</thead>
						<tbody>
							<tr>
								<td>Exact matches</td>
								<td>✅ Excellent</td>
								<td>⚠️ Good</td>
							</tr>
							<tr>
								<td>Concept matches</td>
								<td>❌ None</td>
								<td>✅ Excellent</td>
							</tr>
							<tr>
								<td>Speed</td>
								<td>⚡ Very fast</td>
								<td>🔄 Fast (uses vectors)</td>
							</tr>
							<tr>
								<td>Setup required</td>
								<td>✅ None</td>
								<td>⚠️ Vectorization needed</td>
							</tr>
							<tr>
								<td>Understanding context</td>
								<td>❌ Limited</td>
								<td>✅ Excellent</td>
							</tr>
						</tbody>
					</table>
				</div>

				<div class="tips">
					<h3>💡 Pro Tips</h3>
					<ul>
						<li><strong>Start with keyword search</strong> for specific terms</li>
						<li><strong>Use semantic search</strong> when keyword results are limited</li>
						<li><strong>Combine both</strong> - try keyword first, then semantic for broader results</li>
						<li><strong>Check relevance scores</strong> - higher % means better match</li>
						<li><strong>Use context previews</strong> to quickly identify relevant results</li>
					</ul>
				</div>
			</div>
		</div>
	</div>
{/if}

<style>
	.modal-overlay {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background: rgba(0, 0, 0, 0.5);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.modal-content {
		background: white;
		border-radius: 12px;
		max-width: 900px;
		width: 90%;
		max-height: 90vh;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.modal-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 1.5rem;
		border-bottom: 1px solid #e5e5e5;
	}

	.modal-header h2 {
		margin: 0;
		color: #1a1a1a;
	}

	.close-btn {
		background: none;
		border: none;
		font-size: 1.5rem;
		cursor: pointer;
		color: #666;
		padding: 0;
		width: 2rem;
		height: 2rem;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 50%;
		transition: background 0.2s ease;
	}

	.close-btn:hover {
		background: #f0f0f0;
	}

	.modal-body {
		padding: 1.5rem;
		overflow-y: auto;
	}

	.search-type-comparison {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 2rem;
		margin-bottom: 2rem;
	}

	.search-type {
		padding: 1.5rem;
		border-radius: 8px;
		border: 2px solid #e5e5e5;
	}

	.search-type.keyword {
		border-color: #0066cc;
		background: #f0f7ff;
	}

	.search-type.semantic {
		border-color: #9c27b0;
		background: #f8f0ff;
	}

	.search-type h3 {
		margin-top: 0;
		margin-bottom: 0.5rem;
	}

	.when-to-use h4 {
		margin-top: 1rem;
		margin-bottom: 0.5rem;
	}

	.when-to-use ul {
		margin: 0;
		padding-left: 1.5rem;
	}

	.when-to-use li {
		margin-bottom: 0.25rem;
	}

	.examples {
		margin-top: 1rem;
	}

	.examples h4 {
		margin-bottom: 0.5rem;
	}

	.example {
		background: white;
		padding: 0.75rem;
		border-radius: 6px;
		margin-bottom: 0.5rem;
		border: 1px solid rgba(0, 0, 0, 0.1);
	}

	.example strong {
		display: block;
		margin-bottom: 0.25rem;
		color: #0066cc;
	}

	.example p {
		margin: 0.25rem 0;
		font-size: 0.875rem;
	}

	.example small {
		display: block;
		margin-top: 0.25rem;
		color: #666;
		font-style: italic;
	}

	.requirements {
		margin-top: 1rem;
		padding: 0.75rem;
		background: #fff3cd;
		border-radius: 6px;
		border: 1px solid #ffc107;
	}

	.requirements h4 {
		margin-top: 0;
		margin-bottom: 0.5rem;
		color: #856404;
	}

	.requirements p {
		margin: 0;
		font-size: 0.875rem;
		color: #856404;
	}

	.comparison-table {
		margin: 2rem 0;
	}

	.comparison-table h3 {
		margin-bottom: 1rem;
	}

	.comparison-table table {
		width: 100%;
		border-collapse: collapse;
	}

	.comparison-table th,
	.comparison-table td {
		padding: 0.75rem;
		text-align: left;
		border-bottom: 1px solid #e5e5e5;
	}

	.comparison-table th {
		background: #f9f9f9;
		font-weight: 600;
	}

	.tips {
		background: #f0f7ff;
		padding: 1.5rem;
		border-radius: 8px;
		border: 1px solid #0066cc;
	}

	.tips h3 {
		margin-top: 0;
		margin-bottom: 1rem;
		color: #0066cc;
	}

	.tips ul {
		margin: 0;
		padding-left: 1.5rem;
	}

	.tips li {
		margin-bottom: 0.5rem;
		line-height: 1.5;
	}

	.tips strong {
		color: #0066cc;
	}
</style>