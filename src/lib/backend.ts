import { invoke } from '@tauri-apps/api/core';

/** Kontrak `Backend` (RENCANA_NODE_MOBILE.md, disalin dan disederhanakan dari zevrigo-node-desktop-regtest,
 * 23 Des 2026): node dan penambang berjalan LANGSUNG di CPU HP ini sendiri lewat crate `mesin-mobile`
 * (dipanggil Tauri lewat FFI, bukan sidecar). Beda dari desktop: tanpa mode VPS, tanpa jeda tutup rapi
 * (lifecycle Android berbeda dari desktop), tanpa `detailGalat` terpisah (mesin-mobile hanya menyimpan satu
 * pesan galat per keadaan, bukan pesan+detail teknis seperti sidecar desktop yang mem-parsing stdout). */

export type StatusNode = 'mati' | 'menyala' | 'menyambung' | 'mengejar' | 'sinkron' | 'galat';
export type StatusTambang = 'berhenti' | 'menambang' | 'menunggu' | 'galat';
export type Tema = 'sistem' | 'terang' | 'gelap';

export interface KeadaanNode {
  status: StatusNode;
  tinggiLokal: number | null;
  tinggiJaringan: number | null;
  rekan: number;
  folderData: string;
  pesanGalat: string | null;
}

export interface BlokDitemukan {
  tinggi: number;
  idBlok: string;
  waktu: number;
}

export interface KeadaanTambang {
  status: StatusTambang;
  alamat: string | null;
  jedaDetik: number;
  sisaJedaDetik: number | null;
  blokSesiIni: number;
  blokTerakhir: BlokDitemukan[];
  pesanGalat: string | null;
}

export interface BarisLog {
  waktu: number;
  sumber: 'node' | 'penambang' | 'aplikasi';
  tingkat: 'info' | 'peringatan' | 'galat';
  teks: string;
}

export interface Pengaturan {
  alamatHadiah: string;
  jedaDetik: 60 | 120 | 300;
}

export interface HasilPeriksaAlamat {
  sah: boolean;
  alasan: 'kosong' | 'format' | 'jaringan-lain' | null;
}

export interface InfoAplikasi {
  versi: string;
}

export interface Backend {
  info(): Promise<InfoAplikasi>;
  muatPengaturan(): Promise<Pengaturan>;
  simpanPengaturan(p: Pengaturan): Promise<void>;
  nyalakanNode(): Promise<void>;
  hentikanNode(): Promise<void>;
  keadaanNode(): Promise<KeadaanNode>;
  periksaAlamat(alamat: string): Promise<HasilPeriksaAlamat>;
  mulaiTambang(alamat: string, jedaDetik: number): Promise<void>;
  berhentiTambang(): Promise<void>;
  keadaanTambang(): Promise<KeadaanTambang>;
  logTerbaru(sejakWaktu: number | null): Promise<BarisLog[]>;
  bukaTautan(url: string): Promise<void>;
  salinTeks(teks: string): Promise<void>;
}

/** Nama perintah Tauri di src-tauri/src/perintah.rs. Argumen satu kata agar nama JavaScript sama dengan nama Rust. */
function createTauriBackend(): Backend {
  return {
    info: () => invoke<InfoAplikasi>('info'),
    muatPengaturan: () => invoke<Pengaturan>('muat_pengaturan'),
    simpanPengaturan: async (p: Pengaturan) => {
      await invoke('simpan_pengaturan', { pengaturan: p });
    },
    nyalakanNode: async () => {
      await invoke('nyalakan_node');
    },
    hentikanNode: async () => {
      await invoke('hentikan_node');
    },
    keadaanNode: () => invoke<KeadaanNode>('keadaan_node'),
    periksaAlamat: (alamat: string) => invoke<HasilPeriksaAlamat>('periksa_alamat', { alamat }),
    mulaiTambang: async (alamat: string, jedaDetik: number) => {
      await invoke('mulai_tambang', { alamat, jeda: jedaDetik });
    },
    berhentiTambang: async () => {
      await invoke('berhenti_tambang');
    },
    keadaanTambang: () => invoke<KeadaanTambang>('keadaan_tambang'),
    logTerbaru: (sejakWaktu: number | null) => invoke<BarisLog[]>('log_terbaru', { sejak: sejakWaktu }),
    bukaTautan: async (url: string) => {
      await invoke('buka_tautan', { url });
    },
    salinTeks: async (teks: string) => {
      await navigator.clipboard.writeText(teks);
    },
  };
}

/** `true` bila berjalan di WebView Tauri (bukan browser `npm run dev` tanpa Tauri). */
export function diTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export const backend: Backend = createTauriBackend();
