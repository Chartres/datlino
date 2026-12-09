import { test, expect } from '@playwright/test';
import { defaultCorpus, installMockTauri } from '../fixtures/mock-tauri';

/**
 * Pája has predicted her accuracy before four sessions. On Pokrok she sees
 * each forecast next to the result and the gap in words. Level, XP, the
 * streak and badges are gone (SIGNATURE.md proposal 1, chosen 9 Dec 2026).
 */
test('Pokrok shows forecast against result and the gap in words', async ({ page }) => {
  const now = Date.now() / 1000;
  await installMockTauri(
    page,
    defaultCorpus({
      sessionsCompleted: 4,
      wpmBaseline: 34,
      accuracyBaseline: 88,
      calibration: [
        { session_id: 4, predicted: 90, actual: null, created_at: now - 600 },
        { session_id: 3, predicted: 92, actual: 85, created_at: now - 86400 },
        { session_id: 2, predicted: 90, actual: 86, created_at: now - 2 * 86400 },
        { session_id: 1, predicted: 95, actual: 88, created_at: now - 3 * 86400 }
      ]
    })
  );
  await page.goto('/progress');

  await expect(page.getByText('Odhaduješ o 6 bodů víc, než napíšeš.')).toBeVisible();
  await expect(page.locator('table.cal tbody tr')).toHaveCount(4);
  await expect(page.locator('table.cal tbody tr').nth(1)).toContainText('+7');
  await expect(page.getByText('Úroveň')).toHaveCount(0);
  await expect(page.getByText('Odznaky')).toHaveCount(0);
  await expect(page.getByText('XP')).toHaveCount(0);
  await expect(page.getByText('🔥')).toHaveCount(0);

  await page.screenshot({
    path: 'research/playwright/screenshots/paja-pokrok-calibration.png',
    fullPage: true
  });
});
