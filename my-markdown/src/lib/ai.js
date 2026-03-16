/**
 * AI utilities and helper functions
 */

import { invoke } from '@tauri-apps/api/core'

/**
 * @typedef {Object} AICompletionOptions
 * @property {string} model
 * @property {number} [maxTokens]
 * @property {number} [temperature]
 * @property {string} [systemPrompt]
 */

/**
 * Complete text with AI
 * @param {string} text
 * @param {AICompletionOptions} options
 * @returns {Promise<string>}
 */
export async function completeText(text, options = {}) {
  return await invoke('complete_text', {
    request: {
      text,
      model: options.model || 'gpt-4'
    }
  })
}

/**
 * Proofread text
 * @param {string} text
 * @param {string} model
 * @returns {Promise<string>}
 */
export async function proofread(text, model = 'gpt-4') {
  return await invoke('proofread', {
    request: {
      text,
      model
    }
  })
}

/**
 * Summarize text
 * @param {string} text
 * @param {string} model
 * @returns {Promise<string>}
 */
export async function summarize(text, model = 'gpt-4') {
  return await invoke('summarize', {
    request: {
      text,
      model
    }
  })
}

/**
 * Format markdown
 * @param {string} text
 * @param {string} model
 * @returns {Promise<string>}
 */
export async function formatMarkdown(text, model = 'gpt-4') {
  return await invoke('format_markdown', {
    request: {
      text,
      model
    }
  })
}

/**
 * AI agent types
 */
export const AgentType = {
  PROOFREAD: 'proofread',
  SUMMARIZE: 'summarize',
  FORMAT: 'format',
  EXPAND: 'expand',
  SIMPLIFY: 'simplify',
}
