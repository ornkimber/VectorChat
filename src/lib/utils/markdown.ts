import { marked } from 'marked';
import hljs from 'highlight.js';

// Configure marked for safe rendering with custom renderer
const renderer = new marked.Renderer();

renderer.code = function(code: { text: string; lang?: string; escaped?: boolean }) {
	const { text, lang } = code;
	const language = lang || '';

	if (language && hljs.getLanguage(language)) {
		try {
			const highlighted = hljs.highlight(text, { language }).value;
			return `<pre><code class="hljs language-${language}">${highlighted}</code></pre>`;
		} catch (err) {
			console.error('Highlight.js error:', err);
		}
	}

	// Auto-detect language
	const autoHighlighted = hljs.highlightAuto(text).value;
	return `<pre><code class="hljs">${autoHighlighted}</code></pre>`;
};

marked.setOptions({
	renderer,
	breaks: true,
	gfm: true,
});

/**
 * Safely render markdown content to HTML
 */
export function renderMarkdown(markdown: string): string {
	if (!markdown) return '';

	try {
		return marked.parse(markdown) as string;
	} catch (error) {
		console.error('Markdown parsing error:', error);
		// Fallback to plain text with basic escaping
		return escapeHtml(markdown);
	}
}

/**
 * Basic HTML escaping for fallback
 */
function escapeHtml(text: string): string {
	const div = document.createElement('div');
	div.textContent = text;
	return div.innerHTML;
}

/**
 * Check if content looks like markdown
 */
export function isMarkdown(content: string): boolean {
	if (!content) return false;

	const markdownIndicators = [
		/^#{1,6}\s/m,           // Headers
		/\*\*.*?\*\*/,          // Bold
		/\*.*?\*/,              // Italic
		/```[\s\S]*?```/,       // Code blocks
		/`[^`]+`/,              // Inline code
		/^\s*[-*+]\s/m,         // Lists
		/^\s*\d+\.\s/m,         // Numbered lists
		/\[.*?\]\(.*?\)/,       // Links
	];

	return markdownIndicators.some(pattern => pattern.test(content));
}

/**
 * Extract plain text preview from markdown
 */
export function getPlainTextPreview(markdown: string, maxLength: number = 200): string {
	if (!markdown) return '';

	// Remove code blocks
	let text = markdown.replace(/```[\s\S]*?```/g, '[code]');

	// Remove inline code
	text = text.replace(/`[^`]+`/g, '');

	// Remove markdown syntax
	text = text
		.replace(/^#{1,6}\s/gm, '')
		.replace(/\*\*/g, '')
		.replace(/\*/g, '')
		.replace(/__/g, '')
		.replace(/_([^_]+)_/g, '$1')
		.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
		.replace(/\n/g, ' ')
		.trim();

	if (text.length > maxLength) {
		text = text.substring(0, maxLength) + '...';
	}

	return text;
}
