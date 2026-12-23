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
