<script lang="ts">
	interface Props {
		conversations: any[];
		loading: boolean;
		onselect?: (id: string) => void;
		onloadmore?: () => void;
	}

	let { conversations, loading, onselect, onloadmore }: Props = $props();

	function formatDate(timestamp: number): string {
		if (!timestamp) return 'Unknown date';
		const date = new Date(timestamp * 1000);
		const now = new Date();
		const diffMs = now.getTime() - date.getTime();
		const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

		if (diffDays === 0) return 'Today';
		if (diffDays === 1) return 'Yesterday';
		if (diffDays < 7) return `${diffDays} days ago`;
		if (diffDays < 30) return `${Math.floor(diffDays / 7)} weeks ago`;
		if (diffDays < 365) return `${Math.floor(diffDays / 30)} months ago`;
		return date.toLocaleDateString();
	}

	function selectConversation(conv: any) {
		console.log('ConversationList: selectConversation called with:', conv);
		onselect?.(conv.id);
	}
</script>

<div class="conversation-list">
	{#each conversations as conv}
		<div
			class="conversation-item"
			on:click={() => selectConversation(conv)}
			role="button"
			tabindex="0"
			on:keydown={(e) => e.key === 'Enter' && selectConversation(conv)}
		>
			<div class="conversation-title">{conv.title || 'New Chat'}</div>
			<div class="conversation-preview">{conv.preview || 'No messages'}</div>
			<div class="conversation-meta">
				<span class="conversation-date">{formatDate(conv.update_time)}</span>
				<span class="conversation-count">{conv.message_count} messages</span>
			</div>
		</div>
	{/each}

	{#if loading}
		<div class="loading-indicator">
			<div class="spinner"></div>
			<span>Loading...</span>
		</div>
	{/if}

	{#if conversations.length === 0 && !loading}
		<div class="empty-state">
			<p>No conversations found</p>
		</div>
	{/if}
</div>

<style>
	.conversation-list {
		flex: 1;
		overflow-y: auto;
		padding: 0.25rem;
	}

	.conversation-item {
		padding: 0.5rem;
		margin-bottom: 0.25rem;
		background: white;
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s ease;
		border: 1px solid transparent;
	}

	.conversation-item:hover {
		background: #f5f5f5;
		border-color: #ddd;
	}

	.conversation-item:focus {
		outline: 1px solid #0066cc;
		outline-offset: 1px;
	}

	.conversation-title {
		font-weight: 600;
		margin-bottom: 0.15rem;
		color: #1a1a1a;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 0.8rem;
	}

	.conversation-preview {
		font-size: 0.7rem;
		color: #666;
		margin-bottom: 0.25rem;
		overflow: hidden;
		text-overflow: ellipsis;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		-webkit-box-orient: vertical;
		line-height: 1.3;
		max-height: 1.82em;
	}

	.conversation-meta {
		display: flex;
		justify-content: space-between;
		font-size: 0.65rem;
		color: #999;
	}

	.loading-indicator {
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0.75rem;
		gap: 0.4rem;
		color: #666;
		font-size: 0.75rem;
	}

	.spinner {
		width: 12px;
		height: 12px;
		border: 2px solid #e0e0e0;
		border-top-color: #0066cc;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.empty-state {
		padding: 1.5rem 0.75rem;
		text-align: center;
		color: #999;
		font-size: 0.75rem;
	}
</style>
