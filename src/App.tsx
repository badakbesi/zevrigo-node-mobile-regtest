import { useEffect } from 'react';
import { ExternalLink } from 'lucide-react';
import { KartuLog } from './components/KartuLog';
import { KartuNode } from './components/KartuNode';
import { KartuTambang } from './components/KartuTambang';
import { Kepala } from './components/Kepala';
import { ErrorBox } from './components/ui';
import { useAppStore } from './lib/store';
import { TEKS } from './lib/i18n';

/**
 * Zevrigo Node Mobile Regtest: node dan penambang menyala LANGSUNG di CPU HP ini sendiri lewat crate
 * `mesin-mobile` (library, dipanggil Tauri lewat FFI -- bukan sidecar proses terpisah seperti
 * zevrigo-node-desktop-regtest, lihat RENCANA_NODE_MOBILE.md dan Q335). Disalin dan disesuaikan dari `App` di
 * zevrigo-node-desktop-regtest 23 Des 2026 (tanpa modal "sedang menutup" -- lifecycle Android berbeda dari
 * desktop; tanpa simulasi galat dev-only).
 */
export default function App() {
  const inisialisasi = useAppStore((s) => s.inisialisasi);
  const bahasa = useAppStore((s) => s.bahasa);
  const t = TEKS[bahasa];
  const bukaTautan = useAppStore((s) => s.bukaTautan);
  const galatSambung = useAppStore((s) => s.galatSambung);
  const salinTeks = useAppStore((s) => s.salinTeks);

  useEffect(() => {
    let berhenti: (() => void) | undefined;
    let dibatalkan = false;

    void inisialisasi().then((fn) => {
      if (dibatalkan) {
        fn();
      } else {
        berhenti = fn;
      }
    });

    return () => {
      dibatalkan = true;
      if (berhenti) {
        berhenti();
      }
    };
  }, [inisialisasi]);

  return (
    <div className="min-h-screen flex flex-col bg-slate-50 dark:bg-slate-950 text-slate-900 dark:text-slate-100">
      <Kepala />

      <main className="flex-1 max-w-xl w-full mx-auto px-4 py-3 space-y-3">
        {galatSambung && <ErrorBox pesan={galatSambung} onSalinDetail={salinTeks} />}
        <KartuNode />
        <KartuTambang />
        <KartuLog />
      </main>

      <footer className="border-t border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900">
        <div className="max-w-xl mx-auto px-4 py-2.5 flex flex-wrap items-center gap-4 text-xs text-slate-500 dark:text-slate-400">
          <button
            type="button"
            onClick={() => void bukaTautan('https://zevrigo.online/')}
            className="inline-flex items-center gap-1 hover:text-slate-900 dark:hover:text-slate-100 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-500 rounded"
          >
            <span>{t.kaki.panduan}</span>
            <ExternalLink className="w-3 h-3" aria-hidden="true" />
          </button>
          <button
            type="button"
            onClick={() => void bukaTautan('https://zevrigo-regtest-explorer.zevrigo.online')}
            className="inline-flex items-center gap-1 hover:text-slate-900 dark:hover:text-slate-100 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-500 rounded"
          >
            <span>{t.kaki.explorer}</span>
            <ExternalLink className="w-3 h-3" aria-hidden="true" />
          </button>
        </div>
      </footer>
    </div>
  );
}
