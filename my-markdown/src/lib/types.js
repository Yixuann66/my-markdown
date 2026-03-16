/**
 * Type definitions for the application
 */

/**
 * @typedef {Object} Note
 * @property {number|null} id
 * @property {string} title
 * @property {string} content
 * @property {string} [created_at]
 * @property {string} [updated_at]
 */

/**
 * @typedef {Object} AIRequest
 * @property {string} text
 * @property {string} model
 */

/**
 * @typedef {Object} AIResponse
 * @property {string} result
 */

/**
 * @typedef {Object} ProviderConfig
 * @property {string|null} apiKey
 * @property {string|null} baseUrl
 * @property {string} model
 */

export {}
