import { test, expect } from '@playwright/test';

// Mock Tauri APIs for browser testing
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    // Mock Tauri invoke function
    (window as any).__TAURI__ = {
      core: {
        invoke: async (cmd: string, args?: any) => {
          console.log(`Mock invoke: ${cmd}`, args);
          if (cmd === 'get_notes') {
            return [
              { id: 1, title: 'Test Note', content: '# Test Note\n\nThis is test content.', created_at: '2024-01-01', updated_at: '2024-01-01' }
            ];
          }
          if (cmd === 'save_note') {
            return 1;
          }
          if (cmd === 'delete_note') {
            return null;
          }
          return null;
        }
      }
    };

    // Mock Tauri plugins
    (window as any).__TAURI_PLUGINS__ = {
      dialog: {
        open: async () => null,
        save: async () => null
      },
      fs: {
        readTextFile: async () => '',
        writeTextFile: async () => null
      }
    };
  });
});

test.describe('Editor Layout', () => {
  test('should display editor layout', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('.editor-layout')).toBeVisible();
    await expect(page.locator('.sidebar-container')).toBeVisible();
    await expect(page.locator('.main-area')).toBeVisible();
  });

  test('should display toolbar with buttons', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('.toolbar')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Save' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Import' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Export' })).toBeVisible();
  });

  test('should display note title input', async ({ page }) => {
    await page.goto('/');
    const titleInput = page.locator('.title-input');
    await expect(titleInput).toBeVisible();
  });

  test('should have toggle preview button', async ({ page }) => {
    await page.goto('/');
    const toggleBtn = page.getByRole('button', { name: /preview/i });
    await expect(toggleBtn).toBeVisible();
  });

  test('should display markdown formatting buttons', async ({ page }) => {
    await page.goto('/');
    // Use title attribute to locate buttons
    await expect(page.locator('button[title="Bold"]')).toBeVisible();
    await expect(page.locator('button[title="Italic"]')).toBeVisible();
    await expect(page.locator('button[title="Code"]')).toBeVisible();
    await expect(page.locator('button[title="Heading"]')).toBeVisible();
    await expect(page.locator('button[title="Link"]')).toBeVisible();
  });
});

test.describe('Import/Export Buttons', () => {
  test('should have Import button with correct title', async ({ page }) => {
    await page.goto('/');
    const importBtn = page.getByRole('button', { name: 'Import' });
    await expect(importBtn).toBeVisible();
    await expect(importBtn).toHaveAttribute('title', 'Import Markdown File');
  });

  test('should have Export button with correct title', async ({ page }) => {
    await page.goto('/');
    const exportBtn = page.getByRole('button', { name: 'Export' });
    await expect(exportBtn).toBeVisible();
    await expect(exportBtn).toHaveAttribute('title', 'Export as Markdown File');
  });
});
