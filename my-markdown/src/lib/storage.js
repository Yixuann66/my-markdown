/**
 * Local storage utilities
 */

const PREFIX = 'my-markdown:'

/**
 * Get item from local storage
 * @param {string} key
 * @returns {any}
 */
export function get(key) {
  const item = localStorage.getItem(`${PREFIX}${key}`)
  if (!item) return null
  try {
    return JSON.parse(item)
  } catch {
    return item
  }
}

/**
 * Set item in local storage
 * @param {string} key
 * @param {any} value
 */
export function set(key, value) {
  localStorage.setItem(`${PREFIX}${key}`, JSON.stringify(value))
}

/**
 * Remove item from local storage
 * @param {string} key
 */
export function remove(key) {
  localStorage.removeItem(`${PREFIX}${key}`)
}

/**
 * Clear all my-markdown items
 */
export function clear() {
  const keys = Object.keys(localStorage)
  keys.forEach(key => {
    if (key.startsWith(PREFIX)) {
      localStorage.removeItem(key)
    }
  })
}
