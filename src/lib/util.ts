// Utilitas kecil dipakai lib/store.ts (galat generik, tema, dan bahasa disimpan di HP). Disalin dan disesuaikan
// dari zevrigo-node-desktop-regtest/src/lib/util.ts (23 Des 2026).

import type { Tema } from './backend';
import type { Lang } from './i18n';

/** Galat dari perintah Tauri (`{kode, pesan}`) atau JavaScript. */
export interface GalatAplikasi {
  kode: string;
  pesan: string;
}

export function keGalat(e: unknown): GalatAplikasi {
  if (typeof e === 'object' && e !== null && 'kode' in e && 'pesan' in e) {
    const o = e as { kode: unknown; pesan: unknown };
    return { kode: String(o.kode), pesan: String(o.pesan) };
  }
  if (e instanceof Error) {
    return { kode: 'sistem', pesan: e.message };
  }
  return { kode: 'sistem', pesan: String(e) };
}

const KUNCI_TEMA = 'zevrigo-node-mobile-tema';

/** Tema tampilan disimpan di HP (localStorage WebView, bukan di backend -- pengaturan backend hanya untuk
 * alamat hadiah dan jeda tambang, sama pola dengan desktop). */
export function temaLokal(): Tema {
  if (typeof localStorage === 'undefined') {
    return 'sistem';
  }
  const tema = localStorage.getItem(KUNCI_TEMA);
  return tema === 'terang' || tema === 'gelap' ? tema : 'sistem';
}

export function simpanTemaLokal(tema: Tema): void {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem(KUNCI_TEMA, tema);
  }
}

const KUNCI_BAHASA = 'zevrigo-node-mobile-bahasa';

/** Bahasa antarmuka, disimpan di HP (bukan di backend). */
export function bahasaLokal(): Lang {
  if (typeof localStorage === 'undefined') {
    return 'id';
  }
  return localStorage.getItem(KUNCI_BAHASA) === 'en' ? 'en' : 'id';
}

export function simpanBahasaLokal(bahasa: Lang): void {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem(KUNCI_BAHASA, bahasa);
  }
}
