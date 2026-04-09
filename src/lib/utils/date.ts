/**
 * Format a timestamp into a human-readable date string
 */
export function formatDate(timestamp: number): string {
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

/**
 * Format a timestamp into a detailed date/time string
 */
export function formatDateTime(timestamp: number): string {
	if (!timestamp) return 'Unknown';

	return new Date(timestamp * 1000).toLocaleString();
}

/**
 * Group conversations by time period
 */
export function groupByTimePeriod(conversations: any[]): Record<string, any[]> {
	const groups: Record<string, any[]> = {
		'Today': [],
		'Yesterday': [],
		'Last 7 Days': [],
		'Last 30 Days': [],
		'Last 3 Months': [],
		'Older': []
	};

	const now = new Date();

	for (const conv of conversations) {
		const convDate = new Date(conv.update_time * 1000);
		const diffMs = now.getTime() - convDate.getTime();
		const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

		if (diffDays === 0) {
			groups['Today'].push(conv);
		} else if (diffDays === 1) {
			groups['Yesterday'].push(conv);
		} else if (diffDays < 7) {
			groups['Last 7 Days'].push(conv);
		} else if (diffDays < 30) {
			groups['Last 30 Days'].push(conv);
		} else if (diffDays < 90) {
			groups['Last 3 Months'].push(conv);
		} else {
			groups['Older'].push(conv);
		}
	}

	// Remove empty groups
	return Object.fromEntries(
		Object.entries(groups).filter(([_, convs]) => convs.length > 0)
	);
}
