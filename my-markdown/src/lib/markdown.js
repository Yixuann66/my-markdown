/**
 * Markdown utilities
 */

import { marked } from 'marked'

// Configure marked
marked.setOptions({
  breaks: true,
  gfm: true,
})

/**
 * Parse markdown to HTML
 * @param {string} markdown
 * @returns {string} HTML
 */
export function parseMarkdown(markdown) {
  return marked.parse(markdown)
}

/**
 * Extract title from markdown content
 * @param {string} content
 * @returns {string}
 */
export function extractTitle(content) {
  const firstLine = content.split('\n')[0]
  if (firstLine.startsWith('# ')) {
    return firstLine.slice(2).trim()
  }
  return 'Untitled'
}

/**
 * Get word count
 * @param {string} text
 * @returns {number}
 */
export function getWordCount(text) {
  return text.trim().split(/\s+/).filter(word => word.length > 0).length
}

/**
 * Get reading time (assuming 200 words per minute)
 * @param {string} text
 * @returns {number} minutes
 */
export function getReadingTime(text) {
  const words = getWordCount(text)
  return Math.ceil(words / 200)
}
