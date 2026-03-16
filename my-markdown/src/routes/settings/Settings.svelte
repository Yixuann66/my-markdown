<script>
  import { onMount } from 'svelte'
  import { createEventDispatcher } from 'svelte'
  import { theme } from '../../lib/stores/theme.js'

  const dispatch = createEventDispatcher()

  let apiKeys = {
    openai: '',
    anthropic: '',
    deepseek: ''
  }

  let selectedModel = 'gpt-4'
  let selectedTheme = 'system'
  let fontSize = 14

  let availableModels = [
    { provider: 'OpenAI', model: 'gpt-4' },
    { provider: 'OpenAI', model: 'gpt-3.5-turbo' },
    { provider: 'Anthropic', model: 'claude-3-5-sonnet-20241022' },
    { provider: 'Anthropic', model: 'claude-3-haiku-20240307' },
    { provider: 'DeepSeek', model: 'deepseek-chat' },
  ]

  let themeOptions = [
    { value: 'system', label: 'System' },
    { value: 'dark', label: 'Dark' },
    { value: 'light', label: 'Light' },
  ]

  onMount(() => {
    loadSettings()
  })

  async function loadSettings() {
    // Load settings from local storage
    const storedKeys = localStorage.getItem('ai-api-keys')
    if (storedKeys) {
      apiKeys = JSON.parse(storedKeys)
    }

    const storedModel = localStorage.getItem('selected-model')
    if (storedModel) {
      selectedModel = storedModel
    }

    const storedTheme = localStorage.getItem('theme')
    if (storedTheme) {
      selectedTheme = storedTheme
    }

    const storedFontSize = localStorage.getItem('font-size')
    if (storedFontSize) {
      fontSize = parseInt(storedFontSize)
    }
  }

  function saveSettings() {
    localStorage.setItem('ai-api-keys', JSON.stringify(apiKeys))
    localStorage.setItem('selected-model', selectedModel)
    localStorage.setItem('font-size', fontSize.toString())

    // Update theme
    theme.set(selectedTheme)

    alert('Settings saved!')
  }

  // Immediately apply theme change on selection
  function handleThemeChange(e) {
    selectedTheme = e.target.value
    theme.set(selectedTheme)
  }

  async function testConnection() {
    alert('Connection test would be implemented here')
  }
</script>

<div class="settings-page">
  <div class="settings-header">
    <button class="back-btn" on:click={() => dispatch('back')}>
      ← Back to Editor
    </button>
    <h1>Settings</h1>
  </div>

  <section class="settings-section">
    <h2>AI Configuration</h2>

    <div class="setting-item">
      <label>OpenAI API Key</label>
      <input
        type="password"
        bind:value={apiKeys.openai}
        placeholder="sk-..."
      />
    </div>

    <div class="setting-item">
      <label>Anthropic API Key</label>
      <input
        type="password"
        bind:value={apiKeys.anthropic}
        placeholder="sk-ant-..."
      />
    </div>

    <div class="setting-item">
      <label>DeepSeek API Key</label>
      <input
        type="password"
        bind:value={apiKeys.deepseek}
        placeholder="..."
      />
    </div>
  </section>

  <section class="settings-section">
    <h2>Model Selection</h2>

    <div class="setting-item">
      <label>Default Model</label>
      <select bind:value={selectedModel}>
        {#each availableModels as m}
          <option value={m.model}>{m.provider} - {m.model}</option>
        {/each}
      </select>
    </div>

    <button class="btn" on:click={testConnection}>
      Test Connection
    </button>
  </section>

  <section class="settings-section">
    <h2>Editor Settings</h2>

    <div class="setting-item">
      <label>Theme</label>
      <select bind:value={selectedTheme} on:change={handleThemeChange}>
        {#each themeOptions as opt}
          <option value={opt.value}>{opt.label}</option>
        {/each}
      </select>
    </div>

    <div class="setting-item">
      <label>Font Size: {fontSize}px</label>
      <input type="range" min="10" max="24" bind:value={fontSize} />
    </div>
  </section>

  <section class="settings-section actions">
    <button class="btn primary" on:click={saveSettings}>
      Save Settings
    </button>
  </section>
</div>

<style>
  .settings-page {
    padding: 2rem;
    max-width: 800px;
    margin: 0 auto;
    background: var(--bg-primary);
    color: var(--text-primary);
    min-height: 100vh;
  }

  .settings-header {
    display: flex;
    align-items: center;
    gap: 1rem;
    margin-bottom: 2rem;
  }

  .back-btn {
    padding: 0.5rem 1rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    cursor: pointer;
    font-size: 14px;
    transition: background 0.2s;
  }

  .back-btn:hover {
    background: var(--bg-hover);
  }

  h1 {
    margin: 0;
    font-size: 2rem;
    color: var(--text-primary);
  }

  h2 {
    margin: 1.5rem 0 1rem;
    font-size: 1.25rem;
    color: var(--text-primary);
    border-bottom: 1px solid var(--border-color);
    padding-bottom: 0.5rem;
  }

  .settings-section {
    margin-bottom: 2rem;
  }

  .setting-item {
    margin-bottom: 1rem;
  }

  label {
    display: block;
    margin-bottom: 0.5rem;
    font-weight: 500;
    color: var(--text-secondary);
  }

  input[type="text"],
  input[type="password"],
  input[type="number"],
  input[type="range"],
  select {
    width: 100%;
    max-width: 400px;
    padding: 0.75rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 14px;
  }

  input[type="range"] {
    padding: 0;
    height: 8px;
    cursor: pointer;
  }

  input:focus, select:focus {
    outline: none;
    border-color: var(--accent-color);
  }

  .actions {
    display: flex;
    gap: 1rem;
  }

  .btn {
    padding: 0.75rem 1.5rem;
    background: var(--bg-input);
    border: 1px solid var(--border-light);
    border-radius: 4px;
    color: var(--text-primary);
    cursor: pointer;
    font-size: 14px;
    transition: background 0.2s;
  }

  .btn:hover {
    background: var(--bg-hover);
  }

  .btn.primary {
    background: var(--accent-color);
    border-color: var(--accent-color);
    color: #fff;
  }

  .btn.primary:hover {
    background: var(--accent-hover);
  }
</style>
