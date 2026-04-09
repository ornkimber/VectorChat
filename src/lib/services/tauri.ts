// Tauri API types and invoke helper
import { invoke as tauriInvoke } from '@tauri-apps/api/core';

export function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	return tauriInvoke<T>(cmd, args);
}

// Type definitions for our Tauri commands
export interface Conversation {
	id: string;
	title: string;
	create_time: number;
	update_time: number;
	current_node_id?: string;
	message_count: number;
}

export interface Message {
	id: string;
	conversation_id: string;
	parent_id?: string;
	author_role: string;
	content: string;
	content_type: string;
	create_time: number;
	update_time?: number;
	depth: number;
	position: number;
	recipient?: string;
	status?: string;
	end_turn?: boolean;
	weight?: number;
	has_code: boolean;
	has_rich_content: boolean;
}

export interface ConversationDetail {
	conversation: Conversation;
	messages: Message[];
}

export interface SearchResult {
	conversation_id: string;
	conversation_title: string;
	message_id: string;
	content: string;
	author_role: string;
	rank: number;
}

export interface VectorizationStatus {
	total_messages: number;
	vectorized_messages: number;
	has_vectors: boolean;
}

// API functions
export const api = {
	checkDatabase: () =>
		invoke<boolean>('check_database'),

	searchConversations: (query: string) =>
		invoke<SearchResult[]>('search_conversations', { query }),

	searchMessages: (query: string, limit: number) =>
		invoke<SearchResult[]>('search_messages', { query, limit }),

	searchConversationsSemantic: (
		query: string,
		limit?: number,
		includeToolMessages?: boolean,
		includeSystemMessages?: boolean,
		minMessageLength?: number
	) =>
		invoke<SearchResult[]>('search_conversations_semantic', {
			query,
			limit,
			includeToolMessages,
			includeSystemMessages,
			minMessageLength
		}),

	checkVectorizationStatus: () =>
		invoke<VectorizationStatus>('check_vectorization_status'),

	getConversation: (id: string) =>
		invoke<ConversationDetail>('get_conversation', { id }),

	listConversations: (offset: number, limit: number) =>
		invoke<Conversation[]>('list_conversations', { offset, limit }),

	getConversationCount: () =>
		invoke<number>('get_conversation_count'),
};