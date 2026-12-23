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
