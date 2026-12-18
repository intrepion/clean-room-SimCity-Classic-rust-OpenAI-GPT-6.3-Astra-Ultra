import { test, expect } from '@playwright/test';

test('the harbor opens at its configured project path', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await expect(page.getByRole('heading', { name: 'Bellwether Cut' })).toBeVisible();
});

test('after the first visit the project can open offline', async ({ page, context }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 12000 }).toBe(true);
  await context.setOffline(true);
  await page.reload();
  await page.getByRole('button', { name: 'Next tide' }).click();
  await expect(page.getByLabel('Current tide')).toHaveText('High tide');
  await expect(page.getByRole('heading', { name: 'Bellwether Cut' })).toBeVisible();
});

test('paused stepping reaches the next tide without losing a tick', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await expect(page.getByText('Low tide', { exact: true }).first()).toBeVisible();
  await page.getByRole('button', { name: 'Step one tick' }).click();
  await expect(page.getByLabel('Tide changes in')).toHaveText('29.9s');
  await page.getByRole('button', { name: 'Next tide' }).click();
  await expect(page.getByLabel('Current tide')).toHaveText('High tide');
  await expect(page.getByLabel('Tide changes in')).toHaveText('30.0s');
});

test('accelerated play crosses tides and space returns to pause', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await page.getByRole('button', { name: '16×' }).click();
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.getByRole('heading', { name: 'Bellwether Cut' }).click();
  await expect(page.getByLabel('Current tide')).toHaveText('High tide');
  await page.keyboard.press('Space');
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeVisible();
});

test('WebGL2 fallback draws water and land in the shared Rust chart', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  const canvas = page.getByRole('img', { name: 'Harbor chart' });
  await expect(canvas).toBeVisible({ timeout: 12000 });
  await expect.poll(async () => {
    const png = await canvas.screenshot();
    return page.evaluate(async bytes => {
      const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
      const ctx = new OffscreenCanvas(160, 100).getContext('2d');
      ctx.drawImage(bitmap, 0, 0, 160, 100);
      const pixels = ctx.getImageData(0, 0, 160, 100).data;
      let sea = 0, land = 0;
      for (let i = 0; i < pixels.length; i += 4) {
        if (pixels[i + 2] > pixels[i] + 30) sea++;
        if (pixels[i] > pixels[i + 2] + 30) land++;
      }
      return sea > 100 && land > 100;
    }, new Uint8Array(png));
  }, { timeout: 12000 }).toBe(true);
});

test('a ferry preview shows both crews before spending, and can be cancelled', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  const ferry = page.getByRole('button', { name: 'Passenger ferry' });
  await ferry.click();
  await expect(page.getByLabel('Low tide workers')).toHaveText('6');
  await expect(page.getByLabel('High tide workers')).toHaveText('4');
  await expect(page.getByLabel('Treasury')).toHaveText('70');
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByLabel('High tide workers')).toHaveText('0');
  await ferry.click();
  await page.getByRole('button', { name: 'Build', exact: true }).click();
  await expect(page.getByLabel('Treasury')).toHaveText('54');
  await page.getByRole('button', { name: 'Next tide' }).click();
  await page.getByRole('button', { name: 'Next tide' }).click();
  await expect(page.getByLabel('Loaves baked')).toHaveText('10');
});

test('the ferry can meet both targets and keep playing after the deadline', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await page.getByRole('button', { name: 'Passenger ferry' }).click();
  await page.getByRole('button', { name: 'Build', exact: true }).click();
  const next = page.getByRole('button', { name: 'Next tide' });
  for (let i = 0; i < 20; i++) await next.click();
  await expect(page.getByText('Challenge complete')).toBeVisible();
  await expect(page.getByLabel('Loaves baked')).toHaveText('100');
  await expect(page.getByLabel('Staffed shifts')).toHaveText('20');
  await page.getByRole('button', { name: 'Saves', exact: true }).click();
  await expect(page.getByText('State 76fa8d44ed996bd5 · Tick 6000')).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();
  await next.click();
  await expect(page.getByLabel('Loaves baked')).toHaveText('106');
});

test('loading an earlier local save leaves both timelines available', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  const saves = page.getByRole('button', { name: 'Saves', exact: true });
  await saves.click();
  await page.getByRole('button', { name: 'Save a copy' }).click();
  await page.getByRole('button', { name: 'Close' }).click();
  await page.getByRole('button', { name: 'Next tide' }).click();
  await saves.click();
  await page.getByRole('button', { name: 'Load' }).click();
  await expect(page.getByLabel('Current tide')).toHaveText('Low tide');
  await saves.click();
  await expect(page.getByRole('button', { name: 'Load' })).toHaveCount(2);
});

test('a downloaded save restores portable progress, even after rejecting a damaged import', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await page.getByRole('button', { name: 'Next tide' }).click();
  await page.getByRole('button', { name: 'Saves', exact: true }).click();
  const downloaded = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export' }).click();
  const file = await (await downloaded).path();
  await page.getByRole('button', { name: 'Start over' }).click();
  await page.getByRole('button', { name: 'Saves', exact: true }).click();
  const input = page.locator('input[type="file"]');
  await input.setInputFiles({ name: 'bad.json', mimeType: 'application/json', buffer: Buffer.from('{}') });
  await expect(page.getByText(/Invalid city save/)).toBeVisible();
  await input.setInputFiles(file);
  await expect(page.getByLabel('Current tide')).toHaveText('High tide');
});

test('a phone and desktop can plan from a single screen width and consult the field guide', async ({page}) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  for (const [width, height] of [[1280, 800], [390, 844], [320, 640]]) {
    await page.setViewportSize({ width, height });
    await page.getByRole('button', { name: 'Field guide' }).click();
    await expect(page.getByText('How the bakery works')).toBeVisible();
    await page.getByRole('button', { name: 'Close' }).click();
    await expect(page.getByRole('img', { name: 'Harbor chart' })).toBeInViewport();
    await expect(page.getByRole('button', { name: 'Next tide' })).toBeInViewport();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
});

test('slow frames at 16× still pause at the exact challenge tick', async ({ page }) => {
  const noon = new Date('2026-12-18T12:00:00Z');
  await page.clock.install({ time: noon });
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await page.getByRole('button', { name: 'Passenger ferry' }).click();
  await page.getByRole('button', { name: 'Build', exact: true }).click();
  const next = page.getByRole('button', { name: 'Next tide' });
  for (let i = 0; i < 19; i++) await next.click();
  await page.getByRole('button', { name: '16×' }).click();
  await page.clock.pauseAt(new Date(noon.getTime() + 60000));
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.clock.fastForward(1000);
  await page.clock.fastForward(1000);
  await expect(page.getByText('Challenge complete')).toBeVisible();
  await page.getByRole('button', { name: 'Saves', exact: true }).click();
  await expect(page.getByText('State 76fa8d44ed996bd5 · Tick 6000')).toBeVisible({ timeout: 1500 });
});

test('tracing the bakery trip explains changes before buying a crossing', async ({ page }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  const pin = page.getByRole('button', { name: 'Bakery', exact: true });
  await expect(pin).toBeVisible({ timeout: 1500 });
  await pin.click();
  const route = page.getByRole('img', { name: 'High tide route to the bakery' });
  await expect(route).toBeVisible();
  const note = page.getByRole('status');
  await expect(note).toContainText('The lane floods');
  await page.getByRole('button', { name: 'Passenger ferry' }).click();
  await expect(note).toContainText('4 bakers');
  await expect(page.getByLabel('Treasury')).toHaveText('70');
  await page.getByRole('button', { name: 'Solid causeway' }).click();
  await expect(note).toContainText('blocks the flour barge');
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(note).toContainText('The lane floods');
  await page.keyboard.press('Escape');
  await expect(route).toBeHidden();
});

test('touching the ovens on a phone traces the route even after a resize', async ({ browser }) => {
  const page = await browser.newPage({ hasTouch: true, viewport: { width: 390, height: 844 } });
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  const pin = page.getByRole('button', { name: 'Bakery', exact: true });
  for (const [width, height] of [[390, 844], [844, 390]]) {
    await page.setViewportSize({ width, height });
    const chart = page.getByRole('img', { name: 'Harbor chart' });
    await expect(chart).toBeVisible();
    const size = await chart.boundingBox();
    await chart.tap({ position: { x: size.width * 0.69, y: size.height * 0.39 } });
    await expect(pin).toHaveAttribute('aria-pressed', 'true', { timeout: 1500 });
    await pin.tap();
    await expect(pin).toHaveAttribute('aria-pressed', 'false');
  }
  await page.close();
});

test('the field guide opens the recorded studies offline without navigating away from play', async ({ page, context }) => {
  await page.goto((process.env.BASE_PATH || '/') + 'challenge/');
  await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 12000 }).toBe(true);
  await context.setOffline(true);
  await page.getByRole('button', { name: 'Field guide' }).click();
  for (const [name, label] of [['Desktop study', 'Compare footprints'], ['Headless timings', 'Simulation']]) {
    const link = page.getByRole('link', { name });
    await expect(link).toBeVisible({ timeout: 1500 });
    const opened = context.waitForEvent('page');
    await link.click();
    const report = await opened;
    await expect(report.getByText(label, { exact: true }).first()).toBeVisible();
    await report.close();
  }
  await expect(page.getByText('How the bakery works')).toBeVisible();
});
