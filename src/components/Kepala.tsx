import { AlertTriangle, Languages, Monitor, Moon, Sun, X } from 'lucide-react';
import type { Tema } from '../lib/backend';
import { TEKS } from '../lib/i18n';
import { useAppStore } from '../lib/store';
import { Badge, Button } from './ui';

function ikonTema(tema: Tema) {
  if (tema === 'terang') {
    return <Sun className="w-4 h-4" aria-hidden="true" />;
  }
  if (tema === 'gelap') {
    return <Moon className="w-4 h-4" aria-hidden="true" />;
  }
  return <Monitor className="w-4 h-4" aria-hidden="true" />;
}

export function Kepala() {
  const info = useAppStore((s) => s.info);
  const bahasa = useAppStore((s) => s.bahasa);
  const t = TEKS[bahasa];
  const tema = useAppStore((s) => s.tema);
  const putarTema = useAppStore((s) => s.putarTema);
  const putarBahasa = useAppStore((s) => s.putarBahasa);
  const spandukDitutup = useAppStore((s) => s.spandukDitutup);
  const tutupSpanduk = useAppStore((s) => s.tutupSpanduk);

  function labelTema(nilai: Tema): string {
    if (nilai === 'terang') {
      return t.tema.terang;
    }
    if (nilai === 'gelap') {
      return t.tema.gelap;
    }
    return t.tema.sistem;
  }

  const teksTema = labelTema(tema);
  const labelBahasa = bahasa === 'id' ? 'Indonesia' : 'English';

  return (
    <header className="bg-white dark:bg-slate-900 border-b border-slate-200 dark:border-slate-800">
      <div className="max-w-xl mx-auto px-4 py-3 flex items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2 min-w-0">
          <h1 className="text-base font-semibold tracking-tight text-slate-900 dark:text-slate-100 whitespace-nowrap">
            {t.app.nama}
          </h1>
          <Badge tone="amber">{t.app.lencanaDemo}</Badge>
          <span className="text-xs font-mono tabular-nums text-slate-500 dark:text-slate-400 whitespace-nowrap">
            v{info.versi}
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          <Button
            variant="secondary"
            size="sm"
            onClick={() => putarBahasa()}
            aria-label={`${t.bahasa.labelTombol} (${labelBahasa})`}
            title={labelBahasa}
          >
            <Languages className="w-4 h-4" aria-hidden="true" />
          </Button>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => putarTema()}
            aria-label={`${t.tema.labelTombol} (${teksTema})`}
            title={teksTema}
          >
            {ikonTema(tema)}
          </Button>
        </div>
      </div>

      {!spandukDitutup && (
        <div
          role="region"
          aria-label={t.app.lencanaDemo}
          className="bg-amber-50 dark:bg-amber-950/40 border-t border-amber-200 dark:border-amber-900/60"
        >
          <div className="max-w-xl mx-auto px-4 py-2 flex items-center justify-between gap-3">
            <div className="flex items-center gap-2 text-xs text-amber-900 dark:text-amber-200 min-w-0">
              <AlertTriangle
                aria-hidden="true"
                className="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0"
              />
              <p className="leading-snug">{t.app.spandukPeringatan}</p>
            </div>
            <button
              type="button"
              onClick={tutupSpanduk}
              aria-label={t.app.tutupSpanduk}
              className="p-1 rounded-md text-amber-700 hover:text-amber-950 hover:bg-amber-200/60 dark:text-amber-300 dark:hover:text-amber-100 dark:hover:bg-amber-900/60 transition-colors cursor-pointer shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-500"
            >
              <X className="w-3.5 h-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
      )}
    </header>
  );
}
