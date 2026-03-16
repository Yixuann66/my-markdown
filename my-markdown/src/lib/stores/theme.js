import { writable } from 'svelte/store'

// Check if running in browser
const isBrowser = typeof window !== 'undefined'

// Theme types: 'light' | 'dark' | 'system'
function createThemeStore() {
  const getSystemTheme = () => {
    if (!isBrowser) return 'dark'
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
  }

  const getStoredTheme = () => {
    if (!isBrowser) return 'system'
    return localStorage.getItem('theme') || 'system'
  }

  const { subscribe, set } = writable('system')

  function applyTheme(theme) {
    if (!isBrowser) return

    const effectiveTheme = theme === 'system' ? getSystemTheme() : theme
    document.documentElement.setAttribute('data-theme', effectiveTheme)
  }

  function init() {
    if (!isBrowser) return

    const storedTheme = getStoredTheme()
    set(storedTheme)
    applyTheme(storedTheme)

    // Listen for system theme changes
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
      const currentTheme = localStorage.getItem('theme') || 'system'
      if (currentTheme === 'system') {
        applyTheme('system')
      }
    })
  }

  function setTheme(newTheme) {
    if (isBrowser) {
      localStorage.setItem('theme', newTheme)
    }
    set(newTheme)
    applyTheme(newTheme)
  }

  return {
    subscribe,
    set: setTheme,
    init
  }
}

export const theme = createThemeStore()
