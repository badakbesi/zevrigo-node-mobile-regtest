import { create } from 'zustand';
import { periksaAlamatAwal } from './alamat';
import {
  backend,
  type BarisLog,
  type HasilPeriksaAlamat,
  type InfoAplikasi,
  type KeadaanNode,
  type KeadaanTambang,
  type Pengaturan,
  type Tema,
} from './backend';
import type { Lang } from './i18n';
import { bahasaLokal, keGalat, simpanBahasaLokal, simpanTemaLokal, temaLokal } from './util';

const MAKS_BARIS_LOG = 500;

export type SaringLog = 'semua' | 'node' | 'penambang';

interface AppState {
  /** Pesan bila backend tidak menjawab; `null` bila normal. */
  galatSambung: string | null;
  info: InfoAplikasi;
  pengaturanDimuat: boolean;
  bahasa: Lang;
  pengaturan: Pengaturan;
  spandukDitutup: boolean;
  sedangProsesNode: boolean;
  sedangProsesTambang: boolean;
  hasilAlamat: HasilPeriksaAlamat;
  sedangPeriksaAlamat: boolean;
  node: KeadaanNode;
  tambang: KeadaanTambang;
  log: BarisLog[];
  waktuLogTerakhir: number | null;
  saringLog: SaringLog;
  /** Tema disimpan di HP (localStorage), bukan di backend -- pengaturan backend hanya alamat hadiah + jeda. */
  tema: Tema;

  inisialisasi: (intervalMs?: number) => Promise<() => void>;
  segarkanKeadaan: () => Promise<void>;
  tutupSpanduk: () => void;
  ubahTema: (tema: Tema) => void;
  ubahBahasa: (bahasa: Lang) => void;
  putarBahasa: () => void;
  putarTema: () => void;
  ubahAlamatHadiah: (alamat: string) => Promise<void>;
  ubahJedaDetik: (jeda: 60 | 120 | 300) => Promise<void>;
  ubahSaringLog: (saring: SaringLog) => void;
  nyalakanNode: () => Promise<void>;
  hentikanNode: () => Promise<void>;
  mulaiTambang: () => Promise<void>;
  berhentiTambang: () => Promise<void>;
  bukaTautan: (url: string) => Promise<void>;
  salinTeks: (teks: string) => Promise<void>;
}

let urutanPeriksaAlamat = 0;

export function terapkanTemaDokumen(tema: Tema): void {
  if (typeof document === 'undefined') {
    return;
  }
  const preferensiGelap =
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-color-scheme: dark)').matches;
  const aktifGelap = tema === 'gelap' || (tema === 'sistem' && preferensiGelap);
  document.documentElement.classList.toggle('dark', aktifGelap);
}

export const useAppStore = create<AppState>((set, get) => ({
  galatSambung: null,
  info: { versi: '0.1.0' },
  pengaturanDimuat: false,
  bahasa: bahasaLokal(),
  pengaturan: {
    alamatHadiah: '',
    jedaDetik: 120,
  },
  spandukDitutup: false,
  sedangProsesNode: false,
  sedangProsesTambang: false,
  hasilAlamat: { sah: false, alasan: 'kosong' },
  sedangPeriksaAlamat: false,
  node: {
    status: 'mati',
    tinggiLokal: null,
    tinggiJaringan: null,
    rekan: 0,
    folderData: '',
    pesanGalat: null,
  },
  tambang: {
    status: 'berhenti',
    alamat: null,
    jedaDetik: 120,
    sisaJedaDetik: null,
    blokSesiIni: 0,
    blokTerakhir: [],
    pesanGalat: null,
  },
  log: [],
  waktuLogTerakhir: null,
  saringLog: 'semua',
  tema: temaLokal(),

  async inisialisasi(intervalMs = 1000): Promise<() => void> {
    terapkanTemaDokumen(get().tema);

    const muatAwal = async (): Promise<void> => {
      try {
        const [info, pengaturan] = await Promise.all([backend.info(), backend.muatPengaturan()]);
        set({ info, pengaturan, pengaturanDimuat: true });
        if (pengaturan.alamatHadiah.trim().length > 0) {
          const cekAwal = periksaAlamatAwal(pengaturan.alamatHadiah);
          if (cekAwal.sah) {
            const hasil = await backend.periksaAlamat(pengaturan.alamatHadiah);
            set({ hasilAlamat: hasil });
          } else {
            set({ hasilAlamat: cekAwal });
          }
        }
      } catch (e) {
        set({ galatSambung: keGalat(e).pesan });
      }
    };

    await muatAwal();
    await get().segarkanKeadaan();

    const intervalId = setInterval(() => {
      if (!get().pengaturanDimuat) {
        void muatAwal();
      }
      void get().segarkanKeadaan();
    }, intervalMs);

    let mediaQuery: MediaQueryList | null = null;
    const tanganiMedia = (): void => {
      if (get().tema === 'sistem') {
        terapkanTemaDokumen('sistem');
      }
    };
    if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
      mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
      mediaQuery.addEventListener('change', tanganiMedia);
    }

    return () => {
      clearInterval(intervalId);
      if (mediaQuery !== null) {
        mediaQuery.removeEventListener('change', tanganiMedia);
      }
    };
  },

  async segarkanKeadaan(): Promise<void> {
    const sejak = get().waktuLogTerakhir;
    let hasil: [KeadaanNode, KeadaanTambang, BarisLog[]];
    try {
      hasil = await Promise.all([
        backend.keadaanNode(),
        backend.keadaanTambang(),
        backend.logTerbaru(sejak),
      ]);
    } catch (e) {
      set({ galatSambung: keGalat(e).pesan });
      return;
    }
    const [node, tambang, barisBaru] = hasil;

    set((state) => {
      let logGabungan = state.log;
      let waktuTerakhir = state.waktuLogTerakhir;

      if (barisBaru.length > 0) {
        const gabungan = [...state.log, ...barisBaru];
        logGabungan =
          gabungan.length > MAKS_BARIS_LOG ? gabungan.slice(gabungan.length - MAKS_BARIS_LOG) : gabungan;
        waktuTerakhir = barisBaru[barisBaru.length - 1].waktu;
      }

      return {
        node,
        tambang,
        log: logGabungan,
        waktuLogTerakhir: waktuTerakhir,
        galatSambung: null,
      };
    });
  },

  tutupSpanduk(): void {
    set({ spandukDitutup: true });
  },

  ubahBahasa(bahasa: Lang): void {
    simpanBahasaLokal(bahasa);
    set({ bahasa });
  },

  putarBahasa(): void {
    get().ubahBahasa(get().bahasa === 'id' ? 'en' : 'id');
  },

  ubahTema(tema: Tema): void {
    terapkanTemaDokumen(tema);
    simpanTemaLokal(tema);
    set({ tema });
  },

  putarTema(): void {
    const urutan: Tema[] = ['sistem', 'terang', 'gelap'];
    const berikutnya = urutan[(urutan.indexOf(get().tema) + 1) % urutan.length];
    get().ubahTema(berikutnya);
  },

  async ubahAlamatHadiah(alamat: string): Promise<void> {
    const baru: Pengaturan = { ...get().pengaturan, alamatHadiah: alamat };
    const cekAwal = periksaAlamatAwal(alamat);
    const idPermintaan = ++urutanPeriksaAlamat;

    set({
      pengaturan: baru,
      hasilAlamat: cekAwal,
      sedangPeriksaAlamat: cekAwal.sah,
    });

    if (get().pengaturanDimuat) {
      void backend.simpanPengaturan(baru);
    }

    if (cekAwal.sah) {
      const hasilBackend = await backend.periksaAlamat(alamat);
      if (idPermintaan === urutanPeriksaAlamat) {
        set({ hasilAlamat: hasilBackend, sedangPeriksaAlamat: false });
      }
    }
  },

  async ubahJedaDetik(jedaDetik: 60 | 120 | 300): Promise<void> {
    const baru: Pengaturan = { ...get().pengaturan, jedaDetik };
    set({ pengaturan: baru });
    if (get().pengaturanDimuat) {
      await backend.simpanPengaturan(baru);
    }
  },

  ubahSaringLog(saringLog: SaringLog): void {
    set({ saringLog });
  },

  async nyalakanNode(): Promise<void> {
    set({ sedangProsesNode: true });
    try {
      await backend.nyalakanNode();
      await get().segarkanKeadaan();
    } catch (e) {
      set({ galatSambung: keGalat(e).pesan });
    } finally {
      set({ sedangProsesNode: false });
    }
  },

  async hentikanNode(): Promise<void> {
    set({ sedangProsesNode: true });
    try {
      if (get().tambang.status !== 'berhenti') {
        await backend.berhentiTambang();
      }
      await backend.hentikanNode();
      await get().segarkanKeadaan();
    } catch (e) {
      set({ galatSambung: keGalat(e).pesan });
    } finally {
      set({ sedangProsesNode: false });
    }
  },

  async mulaiTambang(): Promise<void> {
    const { pengaturan } = get();
    set({ sedangProsesTambang: true });
    try {
      await backend.mulaiTambang(pengaturan.alamatHadiah, pengaturan.jedaDetik);
      await get().segarkanKeadaan();
    } catch {
      await get().segarkanKeadaan();
    } finally {
      set({ sedangProsesTambang: false });
    }
  },

  async berhentiTambang(): Promise<void> {
    set({ sedangProsesTambang: true });
    try {
      await backend.berhentiTambang();
      await get().segarkanKeadaan();
    } catch (e) {
      set({ galatSambung: keGalat(e).pesan });
    } finally {
      set({ sedangProsesTambang: false });
    }
  },

  async bukaTautan(url: string): Promise<void> {
    await backend.bukaTautan(url);
  },

  async salinTeks(teks: string): Promise<void> {
    await backend.salinTeks(teks);
  },
}));
