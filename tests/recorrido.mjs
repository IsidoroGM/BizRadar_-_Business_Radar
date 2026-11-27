import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import { chromium } from 'playwright-core';

const desktop = process.argv[2];
const url = process.env.MVP_DEMO_URL ?? 'http://127.0.0.1:1420';
const debug = 'http://127.0.0.1:9237';
const processes = new Set();

async function start() {
  if (!desktop) {
    const browser = await chromium.launch({ channel: 'msedge' });
    const context = await browser.newContext({ acceptDownloads: true });
    const page = await context.newPage();
    await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 60_000 });
    return { page, close: () => browser.close() };
  }
  const processHandle = spawn(desktop, [], {
    env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9237' },
    windowsHide: true,
    stdio: 'ignore',
  });
  processes.add(processHandle);
  let browser;
  for (let i = 0; i < 50; i++) {
    if (processHandle.exitCode !== null) throw new Error('La aplicación de escritorio no arrancó.');
    try { browser = await chromium.connectOverCDP(debug, { timeout: 500 }); break; }
    catch { await delay(250); }
  }
  if (!browser) throw new Error('WebView2 no abrió su canal de prueba.');
  const context = browser.contexts()[0];
  const page = context.pages()[0] ?? await context.waitForEvent('page');
  return { page, close: async () => {
    await browser.close();
    processHandle.kill();
    await new Promise(resolve => processHandle.exitCode !== null || processHandle.signalCode !== null
      ? resolve() : processHandle.once('exit', resolve));
    processes.delete(processHandle);
    await delay(600);
  } };
}

async function waitText(page, text) {
  await page.getByText(text, { exact: false }).first().waitFor({ state: 'visible' });
}
const choose = (page, label, value) => page.getByLabel(label, { exact: true }).selectOption(value);
const search = page => page.getByRole('button', { name: 'Buscar', exact: true });

try {
  let { page, close } = await start();
  await page.getByRole('heading', { name: 'Buscar empresas' }).waitFor();
  await page.waitForFunction(() => !document.querySelector('fieldset')?.disabled);
  if (desktop) await choose(page, 'Modo', 'demo');
  await choose(page, 'Provincia', '');
  await page.getByLabel('Municipio', { exact: true }).fill('');
  await page.getByLabel('Municipio', { exact: true }).fill('Cabanes');
  await waitText(page, 'Hay varios municipios');
  assert.equal(await search(page).isDisabled(), true);
  await page.getByRole('button', { name: /Cabanes · Girona · 17030/ }).click();
  await choose(page, 'Provincia', '28');
  await waitText(page, 'incompatibles');
  assert.equal(await search(page).isDisabled(), true);
  await choose(page, 'Provincia', '17');
  await choose(page, 'Segmento', 'distribuidores-materiales');
  await page.getByLabel('Objetivo', { exact: true }).fill('2');
  await search(page).click();
  await waitText(page, 'Objetivo alcanzado.');
  await page.getByRole('button', { name: 'Ver fuentes' }).first().click();
  await waitText(page, 'Entregabilidad no comprobada');
  await waitText(page, 'INE 17030');
  await page.locator('tbody input[type=checkbox]').first().check();
  await page.getByRole('button', { name: 'Revisar exportación' }).click();
  await waitText(page, '1 verificadas incluidas');
  if (!desktop) {
    for (const format of ['XLSX', 'CSV', 'JSON']) {
      const download = page.waitForEvent('download');
      await page.getByRole('button', { name: format, exact: true }).click();
      assert.match((await download).suggestedFilename(), new RegExp('\\.' + format.toLowerCase() + '$'));
    }
  }
  await page.getByText('Informe de la búsqueda', { exact: true }).click();
  await waitText(page, '2 brutas');
  const originalCount = await page.locator('.history button').count();
  for (const [scenario, reason] of [
    ['escaso', 'Cobertura inferior al objetivo'], ['vacio', 'Sin resultados. Las fuentes ficticias'],
    ['parcial', 'Resultado parcial. Una fuente ficticia'], ['fallo', 'Fallo recuperable. La fuente ficticia'],
  ]) {
    await choose(page, 'Escenario', scenario);
    await search(page).click();
    await waitText(page, reason);
  }
  await page.getByRole('button', { name: 'Reintentar búsqueda' }).click();
  await page.waitForFunction(count => document.querySelectorAll('.history button').length === count, originalCount + 5);
  if (desktop) {
    await close();
    ({ page, close } = await start());
  } else {
    await page.reload();
  }
  await page.waitForFunction(count => document.querySelectorAll('.history button').length === count, originalCount + 5);
  await page.locator('.history button').nth(5).click();
  await waitText(page, 'Objetivo alcanzado.');
  await page.getByRole('button', { name: 'Ver fuentes' }).first().click();
  await waitText(page, 'INE 17030');
  if (desktop && process.env.MVP_TEST_MISSING_BRAVE === '1') {
    const { has_key } = await page.evaluate(() => window.__TAURI_INTERNALS__.invoke('billing_status'));
    if (!has_key) {
      await choose(page, 'Modo', 'real');
      await search(page).click();
      await waitText(page, 'Falta la clave de Brave');
      await page.getByText('Informe de la búsqueda', { exact: true }).click();
      await waitText(page, '0 consultas · 0 lecturas');
    } else {
      console.log('Cuenta configurada. Se omite el escenario sin clave.');
    }
  }
  await close();
  console.log(desktop ? 'Recorrido de escritorio verificado.' : 'Recorrido de navegador y descargas verificado.');
} finally {
  for (const processHandle of processes) processHandle.kill();
}

