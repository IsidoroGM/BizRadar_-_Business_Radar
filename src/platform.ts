import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import { runDemo } from './demo';
import type { Execution, Progress, Query } from './model';

export const desktop = isTauri();
const historyKey = 'empresas-mvp-v1';
export const readHistory = async (): Promise<Execution[]> => desktop
  ? invoke('history')
  : JSON.parse(localStorage.getItem(historyKey) ?? '[]');

export type Billing = { confirmed: boolean; remaining: number; has_key: boolean };
export const billing = () => invoke<Billing>('billing_status');
export const saveBilling = (key: string, available: number, confirmed: boolean) =>
  invoke<Billing>('configure_brave', { key, available, confirmed });

export async function runSearch(query: Query, update: (progress: Progress) => void): Promise<Execution> {
  if (query.mode === 'real') {
    const unlisten = await listen<Progress>('search-progress', event => update(event.payload));
    try {
      return await invoke('real_search', { query });
    } finally {
      unlisten();
    }
  }
  const run = await runDemo(query, update);
  if (desktop) await invoke('save_demo', { run });
  else localStorage.setItem(historyKey, JSON.stringify([run, ...await readHistory()]));
  return run;
}

export async function sourceLink(url: string) {
  if (!['http:', 'https:'].includes(new URL(url).protocol)) {
    throw new Error('La fuente debe usar HTTP o HTTPS.');
  }
  if (desktop) return openUrl(url);
  window.open(url, '_blank', 'noopener,noreferrer');
}

export function saveDesktopExport(id: string, format: string, payload: string | Uint8Array) {
  const bytes = typeof payload === 'string' ? new TextEncoder().encode(payload) : payload;
  return invoke<boolean>('save_export', { id, format, bytes: Array.from(bytes) });
}

