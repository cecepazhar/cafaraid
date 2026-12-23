import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { Wizard } from '../src/lib';
import type { KasusTersimpan } from '../src/lib';
import { mesin } from './mesin-uji';
import { simpananMemori } from './simpanan-uji';

beforeEach(() => {
  window.matchMedia = ((q: string) => ({ matches: q.includes('reduce'), addEventListener() {}, removeEventListener() {} })) as never;
  window.scrollTo = (() => {}) as never;
});
afterEach(cleanup);

const layar = (id: string) => waitFor(() => expect(document.querySelector(`[data-layar="${id}"]`)).toBeTruthy());
const klik = async (nama: string | RegExp) => fireEvent.click(await screen.findByRole('button', { name: nama }));

it('kasus lengkap berjalan dari pembukaan sampai hasil, lalu bisa dilanjutkan', async () => {
  const isi = new Map<string, KasusTersimpan>();
  const { unmount } = render(Wizard, { mesin, simpanan: simpananMemori(isi) });
  await klik('Mulai');
  await layar('A1');
  await klik('Lanjut');
  expect((await screen.findByRole('alert')).textContent).toContain('Pilih laki-laki');
  await fireEvent.click(screen.getByLabelText('Laki-laki'));
  await klik('Lanjut');
  await layar('A2');
  await fireEvent.click(screen.getByLabelText('Ya'));
  await klik('Lanjut');
  await layar('A3');
  await klik('Belum tahu');
  await layar('B1');
  await fireEvent.click(screen.getByLabelText('Ya, istri masih hidup'));
  await klik('Lanjut');
  await layar('B2');
  await fireEvent.click(screen.getAllByLabelText('Sudah wafat')[0]!);
  await fireEvent.click(screen.getAllByLabelText('Masih hidup')[1]!);
  await klik('Lanjut');
  await layar('B3');
  await klik('Tambah Anak laki-laki');
  await klik('Tambah Anak perempuan');
  await klik('Lanjut');
  await layar('B4');

  // Closing here must not lose anything.
  unmount();
  render(Wizard, { mesin, simpanan: simpananMemori(isi) });
  await klik('Lanjutkan kasus');
  await layar('B4');
  await klik('Lanjut');
  await layar('B6');
  await fireEvent.click(screen.getByLabelText('Sudah wafat'));
  await klik('Lanjut');
  await layar('B8');
  await fireEvent.click(screen.getByLabelText('Tidak ada'));
  await klik('Lanjut');
  await layar('C1');
  await klik(/Belum tahu nilainya/);
  await layar('periksa');
  await klik('Hitung pembagian');
  await layar('proses');
  await klik('Lihat hasil');
  await layar('hasil');
  const teks = document.body.textContent!;
  for (const pecahan of ['1/8', '1/6', '17/36', '17/72']) expect(teks).toContain(pecahan);
  expect(teks).toContain('bukan putusan hukum');
  expect([...isi.values()][0]!.proses_dilihat).toBe(true);
});

it('kasus yang tidak didukung tidak menampilkan angka', async () => {
  render(Wizard, { mesin, simpanan: simpananMemori() });
  await klik('Lihat contoh');
  await layar('periksa');
  await klik('Ubah: Adakah keadaan khusus?');
  await layar('B8');
  await fireEvent.click(screen.getByLabelText('Ada yang sedang hamil (calon ahli waris)'));
  await klik('Lanjut');
  await layar('periksa');
  await klik('Hitung pembagian');
  await layar('proses');
  expect(document.querySelector('[data-status="TidakDidukung"]')).toBeTruthy();
  expect(document.querySelector('[data-layar="proses"]')!.textContent).not.toMatch(/Rp|\d\/\d/);
});

const dokumenUji = (paket: 'gratis' | 'keluarga') => {
  const dipanggil: string[] = [];
  return {
    dipanggil,
    dokumen: {
      paket: async () => paket,
      laporan: async (id: string) => (dipanggil.push(`laporan ${id}`), new Uint8Array([1])),
      catatan: async (id: string) => (dipanggil.push(`catatan ${id}`), new Uint8Array([1])),
      harga: '',
      bukaPaket: () => void dipanggil.push('paket')
    }
  };
};
async function sampaiHasil(isi: Map<string, KasusTersimpan>, dokumen: ReturnType<typeof dokumenUji>['dokumen']) {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };
  URL.createObjectURL = () => 'blob:uji';
  URL.revokeObjectURL = () => {};
  render(Wizard, { mesin, simpanan: simpananMemori(isi), layanan: { dokumen } });
  await klik('Lihat contoh');
  await layar('periksa');
  await klik('Hitung pembagian');
  await layar('proses');
  await klik('Lihat hasil');
  await layar('hasil');
}

it('paket gratis melihat tawaran hanya setelah menekan fitur, dan hasil tetap terbuka', async () => {
  const u = dokumenUji('gratis');
  await sampaiHasil(new Map(), u.dokumen);
  expect(screen.queryByText(/Paket Keluarga/)).toBeNull();
  expect(document.body.textContent).toContain('Kenapa segini?');
  await klik('Laporan PDF');
  await screen.findByText('Fitur Paket Keluarga');
  await klik('Lihat paket');
  await klik('Catatan musyawarah');
  await screen.findByText('Fitur Paket Keluarga');
  expect(u.dipanggil).toEqual(['paket']);
});

it('catatan musyawarah hanya dicetak bila jumlahnya cocok, dan tersimpan bersama kasus', async () => {
  const isi = new Map<string, KasusTersimpan>();
  const u = dokumenUji('keluarga');
  await sampaiHasil(isi, u.dokumen);
  const id = [...isi.keys()][0]!;
  await klik('Laporan PDF');
  await waitFor(() => expect(u.dipanggil).toEqual([`laporan ${id}`]));
  await klik('Catatan musyawarah');
  const kolom = (await screen.findAllByLabelText('Hasil kesepakatan')) as HTMLInputElement[];
  expect(kolom.length).toBe(4);
  const nominal = (e: HTMLInputElement) => Number(e.value.replaceAll('.', ''));
  const [satu, dua] = [nominal(kolom[0]!), nominal(kolom[1]!)];
  // Anything still undivided goes to the first person, so the totals can match.
  const kurang = Number(document.querySelector('[data-uji="selisih"] strong')?.textContent?.replace(/\D/g, '') ?? 0);
  await fireEvent.input(kolom[0]!, { target: { value: String(satu + kurang + 1000) } });
  await klik('Buat PDF');
  expect((await screen.findByRole('alert')).textContent).toContain('belum sama');
  expect(u.dipanggil.length).toBe(1);
  await fireEvent.input(kolom[1]!, { target: { value: String(dua - 1000) } });
  await klik('Buat PDF');
  await waitFor(() => expect(u.dipanggil).toEqual([`laporan ${id}`, `catatan ${id}`]));
  expect(isi.get(id)!.kesepakatan!.baris.map((b) => b.rupiah).slice(0, 2)).toEqual([satu + kurang + 1000, dua - 1000]);
});

const TEMUAN = [
  { kunci: 'istri', label: 'Istri', jalur: 'ahli.W', nilai: 1, kutipan: 'seorang istri bernama [Nama 1]' },
  { kunci: 'anak_laki', label: 'Anak laki-laki', jalur: 'ahli.S', nilai: 2, kutipan: 'dua anak laki-laki' }
];
function aiUji(awal: { dewasa?: boolean; kurang?: string | null } = {}) {
  const log: string[] = [];
  const kunci: string[] = [];
  const keadaan = { dewasa: awal.dewasa ?? false, kurang: awal.kurang ?? null };
  let gagal = '';
  const siap = (teks: string) => ({ teks, kepada: 'server uji', kredit_tertinggi: 34, saldo: 100, nama: [['[Nama 1]', 'Kartika']] as [string, string][] });
  const kirim = <T>(teks: string, k: string, isi: T) => {
    log.push(`kirim ${teks}`);
    kunci.push(k);
    if (gagal) throw new Error(gagal);
    return isi;
  };
  return {
    log,
    kunci,
    gagalkan: (g: string) => void (gagal = g),
    ai: {
      status: async () => ({ ...keadaan }),
      nyatakanDewasa: async () => void (keadaan.dewasa = true),
      bukaPengaturan: () => void log.push('pengaturan'),
      siapkanJelaskan: async () => siap('DATA HASIL'),
      jelaskan: async (_: unknown, teks: string, k: string) =>
        kirim(teks, k, { ringkasan: 'Ringkasan uji.', penerima: [{ label: 'Istri', pecahan: '1/8', penjelasan: 'Karena ada anak.', aturan: ['T-02'] }] }),
      siapkanCerita: async (c: string) => siap(`CERITA ${c}`),
      cerita: async (teks: string, k: string) => kirim(teks, k, { isian: TEMUAN, belum_diketahui: ['Ayah', 'Ibu'] })
    }
  };
}
function dialogUji() {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };
}

it('cerita: teks persis ditampilkan, umur dinyatakan, dan hanya isian yang dicentang yang masuk', async () => {
  dialogUji();
  const isi = new Map<string, KasusTersimpan>();
  const u = aiUji();
  render(Wizard, { mesin, simpanan: simpananMemori(isi), layanan: { ai: u.ai } });
  await klik('Isi dari cerita (AI)');
  await layar('cerita');
  await fireEvent.input(screen.getByLabelText(/Siapa yang wafat, dan/), { target: { value: 'kisah' } });
  await klik('Lihat yang akan dikirim');
  await screen.findByText('CERITA kisah');
  await screen.findByText('34 kredit');
  const setuju = screen.getByRole('button', { name: /Setuju dan kirim/ }) as HTMLButtonElement;
  expect(setuju.disabled).toBe(true);
  expect(u.log).toEqual([]);
  await fireEvent.click(screen.getByLabelText('Saya berusia 18 tahun ke atas.'));

  // A retry after a failure keeps the same key, so it cannot be charged twice.
  u.gagalkan('Server tidak menjawab.');
  await klik('Setuju dan kirim');
  await screen.findByText('Server tidak menjawab.');
  u.gagalkan('');
  await klik('Setuju dan kirim');
  await screen.findByText('Periksa satu per satu');
  expect(u.log).toEqual(['kirim CERITA kisah', 'kirim CERITA kisah']);
  expect(new Set(u.kunci).size).toBe(1);

  expect(document.body.textContent).toContain('seorang istri bernama Kartika');
  expect(isi.size).toBe(0);
  const centang = screen.getAllByRole('checkbox') as HTMLInputElement[];
  expect(centang.map((c) => c.checked)).toEqual([false, false]);
  await fireEvent.click(centang[1]!);
  await klik('Pakai 1 isian');
  await layar('A1');
  await waitFor(() => expect(isi.size).toBe(1));
  const k = [...isi.values()][0]!.kasus;
  expect(k.ahli).toEqual({ S: 2 });
  // Nothing counts as answered: the wizard still asks every question.
  expect(k.dijawab).toEqual([]);
});

it('penjelasan AI tidak mengubah hasil, dan batal berarti tidak ada yang dikirim', async () => {
  dialogUji();
  const isi = new Map<string, KasusTersimpan>();
  const u = aiUji({ dewasa: true });
  render(Wizard, { mesin, simpanan: simpananMemori(isi), layanan: { ai: u.ai } });
  await klik('Lihat contoh');
  await layar('periksa');
  await klik('Hitung pembagian');
  await layar('proses');
  await klik('Lihat hasil');
  await layar('hasil');
  await klik('Jelaskan dengan AI');
  await screen.findByText('DATA HASIL');
  await klik('Batal');
  expect(u.log).toEqual([]);
  const sebelum = JSON.stringify([...isi.values()][0]!.kasus);
  await klik('Jelaskan dengan AI');
  await klik('Setuju dan kirim');
  await screen.findByText('Ringkasan uji.');
  expect(document.body.textContent).toContain('Dibuat oleh AI, bisa keliru');
  expect(JSON.stringify([...isi.values()][0]!.kasus)).toBe(sebelum);
});

it('tanpa layanan AI tombolnya tidak ada, dan pengaturan yang kurang dijelaskan', async () => {
  const { unmount } = render(Wizard, { mesin, simpanan: simpananMemori() });
  await screen.findByText('Mulai');
  expect(screen.queryByText(/\(AI\)/)).toBeNull();
  unmount();
  const u = aiUji({ kurang: 'Pilih sumber AI di Pengaturan.' });
  render(Wizard, { mesin, simpanan: simpananMemori(), layanan: { ai: u.ai } });
  await klik('Isi dari cerita (AI)');
  await klik('Lihat yang akan dikirim');
  await screen.findByText('Pilih sumber AI di Pengaturan.');
  await klik('Buka Pengaturan');
  expect(u.log).toEqual(['pengaturan']);
});
