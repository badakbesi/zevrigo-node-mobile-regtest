/** Teks antarmuka dua bahasa (Indonesia bawaan, Inggris). Kunci kedua bahasa wajib sama (diperiksa TypeScript).
 * Disalin dan disesuaikan dari zevrigo-node-desktop-regtest/src/lib/i18n.ts (23 Des 2026) -- bagian `vps` (mode
 * kendali jarak jauh VPS) dibuang karena app ini SELALU menambang di HP sendiri (lihat RENCANA_NODE_MOBILE.md),
 * dan rujukan "komputer ini" diganti "HP ini". */

export type Lang = 'id' | 'en';

const id = {
  app: {
    nama: 'Zevrigo Node Mobile',
    lencanaDemo: 'Jaringan demo (regtest)',
    spandukPeringatan:
      'Koin jaringan demo tidak bernilai. Jangan menukar atau membeli ZVRG demo. Menambang memakai CPU dan baterai HP Anda.',
    tutupSpanduk: 'Tutup pemberitahuan',
  },
  tema: {
    labelTombol: 'Ganti tema tampilan',
    sistem: 'Tema: Sistem',
    terang: 'Tema: Terang',
    gelap: 'Tema: Gelap',
  },
  bahasa: {
    labelTombol: 'Ganti bahasa',
  },
  node: {
    judul: 'Node',
    nyalakan: 'Nyalakan node',
    hentikan: 'Hentikan node',
    sedangMenyalakan: 'Menyalakan...',
    sedangMenghentikan: 'Menghentikan...',
    labelStatus: 'Status node',
    status: {
      mati: 'Mati',
      menyala: 'Menyala',
      menyambung: 'Menyambung ke jaringan',
      mengejar: 'Mengejar chain',
      sinkron: 'Sinkron',
      galat: 'Galat',
    },
    tinggiLokal: 'Tinggi blok lokal',
    tinggiJaringan: 'Tinggi jaringan',
    kemajuanSinkron: (lokal: string, jaringan: string) => `${lokal} dari ${jaringan} blok`,
    rekanTersambung: 'Rekan tersambung',
    folderData: 'Folder data',
    bantuan:
      'Node menambang langsung di HP ini, tersambung sendiri ke seed resmi zevrigo-regtest-seed-p2p.zevrigo.online; RPC hanya di dalam HP ini.',
    konfirmasiHentikanJudul: 'Penambang sedang berjalan',
    konfirmasiHentikanIsi: 'Menghentikan node akan menghentikan penambang terlebih dahulu. Lanjutkan?',
    konfirmasiYa: 'Ya, hentikan semua',
    konfirmasiBatal: 'Batal',
  },
  tambang: {
    judul: 'Menambang',
    labelAlamat: 'Alamat hadiah',
    placeholderAlamat: 'Tempel alamat rzvrg1... dari Zevrigo Wallet',
    tombolTempel: 'Tempel',
    gagalTempel: 'Tidak dapat membaca papan klip. Silakan tempel langsung.',
    statusAlamat: {
      kosong: 'Masukkan alamat penerimaan Zevrigo regtest terlebih dahulu.',
      format: 'Format alamat tidak sesuai. Gunakan alamat rzvrg1 huruf kecil dari Zevrigo Wallet.',
      jaringanLain: 'Alamat ini berasal dari jaringan lain (bukan jaringan demo rzvrg1).',
      sah: 'Alamat sah',
      memeriksa: 'Memeriksa alamat...',
    },
    labelJeda: 'Jeda antar blok',
    opsiJeda: {
      satuMenit: '1 menit',
      duaMenit: '2 menit',
      duaMenitRekomendasi: 'disarankan, adil bagi peserta lain',
      limaMenit: '5 menit',
    },
    mulai: 'Mulai menambang',
    berhenti: 'Berhenti',
    alasanNonaktif: {
      nodeDanAlamat: 'Nyalakan node hingga sinkron dan isi alamat hadiah yang sah.',
      nodeBelumSinkron: 'Tunggu hingga status node Sinkron sebelum mulai menambang.',
      alamatBelumSah: 'Isi alamat hadiah jaringan demo (rzvrg1...) yang sah.',
    },
    labelStatus: 'Status penambang',
    status: {
      berhenti: 'Berhenti',
      menambang: 'Menambang blok...',
      menunggu: 'Menunggu jeda',
    },
    blokSesiIni: 'Blok ditemukan sesi ini',
    daftarBlokJudul: '5 blok terakhir yang ditemukan',
    belumAdaBlok: 'Belum ada blok ditemukan pada sesi ini.',
    tinggiBlokPrefix: 'Blok #',
    lihatDiExplorer: 'Lihat di explorer',
    catatanHadiah: 'Hadiah blok bisa dipakai sesudah 100 blok; saldo dilihat di Zevrigo Wallet.',
  },
  log: {
    judul: 'Log Aktivitas',
    saring: {
      semua: 'Semua',
      node: 'Node',
      penambang: 'Penambang',
    },
    salinLog: 'Salin log',
    tersalin: 'Tersalin',
    laporkanMasalah: 'Laporkan masalah',
    lompatKeBawah: 'Ke baris terbaru',
    kosong: 'Belum ada catatan aktivitas. Nyalakan node untuk memulai.',
    sumber: {
      node: 'node',
      penambang: 'tambang',
      aplikasi: 'app',
    },
  },
  galat: {
    detailTeknis: 'Detail teknis',
    salinDetail: 'Salin detail',
    tersalin: 'Detail tersalin',
  },
  kaki: {
    panduan: 'Panduan',
    explorer: 'Explorer',
  },
};

export type Dict = typeof id;

const en: Dict = {
  app: {
    nama: 'Zevrigo Node Mobile',
    lencanaDemo: 'Demo network (regtest)',
    spandukPeringatan:
      'Demo network coins have no value. Do not trade or buy demo ZVRG. Mining uses your phone\u2019s CPU and battery.',
    tutupSpanduk: 'Dismiss notice',
  },
  tema: {
    labelTombol: 'Change display theme',
    sistem: 'Theme: System',
    terang: 'Theme: Light',
    gelap: 'Theme: Dark',
  },
  bahasa: {
    labelTombol: 'Change language',
  },
  node: {
    judul: 'Node',
    nyalakan: 'Start node',
    hentikan: 'Stop node',
    sedangMenyalakan: 'Starting...',
    sedangMenghentikan: 'Stopping...',
    labelStatus: 'Node status',
    status: {
      mati: 'Off',
      menyala: 'On',
      menyambung: 'Connecting to network',
      mengejar: 'Catching up chain',
      sinkron: 'Synced',
      galat: 'Error',
    },
    tinggiLokal: 'Local block height',
    tinggiJaringan: 'Network height',
    kemajuanSinkron: (lokal: string, jaringan: string) => `${lokal} of ${jaringan} blocks`,
    rekanTersambung: 'Connected peers',
    folderData: 'Data folder',
    bantuan:
      'The node mines directly on this phone, connecting on its own to the official seed zevrigo-regtest-seed-p2p.zevrigo.online; RPC stays inside this phone only.',
    konfirmasiHentikanJudul: 'The miner is running',
    konfirmasiHentikanIsi: 'Stopping the node will stop the miner first. Continue?',
    konfirmasiYa: 'Yes, stop everything',
    konfirmasiBatal: 'Cancel',
  },
  tambang: {
    judul: 'Mining',
    labelAlamat: 'Reward address',
    placeholderAlamat: 'Paste an rzvrg1... address from Zevrigo Wallet',
    tombolTempel: 'Paste',
    gagalTempel: 'Could not read the clipboard. Please paste directly.',
    statusAlamat: {
      kosong: 'Enter a Zevrigo regtest receiving address first.',
      format: 'Invalid address format. Use a lowercase rzvrg1 address from Zevrigo Wallet.',
      jaringanLain: 'This address belongs to another network (not the rzvrg1 demo network).',
      sah: 'Valid address',
      memeriksa: 'Checking address...',
    },
    labelJeda: 'Delay between blocks',
    opsiJeda: {
      satuMenit: '1 minute',
      duaMenit: '2 minutes',
      duaMenitRekomendasi: 'recommended, fair to other participants',
      limaMenit: '5 minutes',
    },
    mulai: 'Start mining',
    berhenti: 'Stop',
    alasanNonaktif: {
      nodeDanAlamat: 'Start the node until it is synced and enter a valid reward address.',
      nodeBelumSinkron: 'Wait until the node status is Synced before you start mining.',
      alamatBelumSah: 'Enter a valid demo network reward address (rzvrg1...).',
    },
    labelStatus: 'Miner status',
    status: {
      berhenti: 'Stopped',
      menambang: 'Mining a block...',
      menunggu: 'Waiting for delay',
    },
    blokSesiIni: 'Blocks found this session',
    daftarBlokJudul: 'Last 5 blocks found',
    belumAdaBlok: 'No blocks found this session yet.',
    tinggiBlokPrefix: 'Block #',
    lihatDiExplorer: 'View in explorer',
    catatanHadiah: 'Block rewards can be spent after 100 blocks; check the balance in Zevrigo Wallet.',
  },
  log: {
    judul: 'Activity Log',
    saring: {
      semua: 'All',
      node: 'Node',
      penambang: 'Miner',
    },
    salinLog: 'Copy log',
    tersalin: 'Copied',
    laporkanMasalah: 'Report an issue',
    lompatKeBawah: 'Jump to latest',
    kosong: 'No activity logged yet. Start the node to begin.',
    sumber: {
      node: 'node',
      penambang: 'miner',
      aplikasi: 'app',
    },
  },
  galat: {
    detailTeknis: 'Technical details',
    salinDetail: 'Copy details',
    tersalin: 'Details copied',
  },
  kaki: {
    panduan: 'Guide',
    explorer: 'Explorer',
  },
};

export const TEKS: Record<Lang, Dict> = { id, en };
