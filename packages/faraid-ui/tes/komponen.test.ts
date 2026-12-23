import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { InputRupiah, KartuBagian, PenghitungOrang, TabelBanding, isiContoh } from '../src/lib';
import { mesin } from './mesin-uji';

afterEach(cleanup);

it('PenghitungOrang menghormati batas', async () => {
  const onubah = vi.fn();
  render(PenghitungOrang, { label: 'Jumlah istri', nilai: 4, maksimum: 4, onubah });
  expect((screen.getByLabelText('Tambah Jumlah istri') as HTMLButtonElement).disabled).toBe(true);
  await fireEvent.click(screen.getByLabelText('Kurangi Jumlah istri'));
  expect(onubah).toHaveBeenLastCalledWith(3);
  await fireEvent.change(screen.getByLabelText('Jumlah istri'), { target: { value: '99' } });
  expect(onubah).toHaveBeenLastCalledWith(4);
});

it('InputRupiah membaca kata dan menandai yang tidak terbaca', async () => {
  const onubah = vi.fn();
  render(InputRupiah, { label: 'Rumah', nilai: 0, onubah });
  const kolom = screen.getByLabelText('Rumah') as HTMLInputElement;
  await fireEvent.input(kolom, { target: { value: '250 juta' } });
  expect(onubah).toHaveBeenLastCalledWith(250_000_000);
  await fireEvent.input(kolom, { target: { value: '250 jutaa' } });
  expect(onubah).toHaveBeenCalledTimes(1);
  expect(kolom.getAttribute('aria-invalid')).toBe('true');
  await fireEvent.input(kolom, { target: { value: '1500000' } });
  expect(kolom.value).toBe('1.500.000');
});

it('KartuBagian dan TabelBanding menampilkan hasil engine apa adanya', async () => {
  const k = await mesin.kasusBaru();
  isiContoh(k);
  k.ahli = { W: 1, D: 1 };
  const h = await mesin.hitung(k, 'khi');
  if (h.status !== 'Final') throw new Error(h.status);
  const putri = h.pembagian.penerima.find((p) => p.kode === 'D')!;
  render(KartuBagian, { penerima: putri, berubah: true });
  expect(document.body.textContent).toContain(putri.pecahan_kelompok);
  expect(document.body.textContent).toContain('Berubah dari hitungan sebelumnya');
  cleanup();
  const banding = await mesin.bandingkan(k);
  render(TabelBanding, { banding });
  expect(document.querySelectorAll('td')).toHaveLength(banding.baris.length * 5);
  expect(document.querySelectorAll('.fr-beda')).toHaveLength(banding.baris.flatMap((b) => b.sel).filter((s) => s.berbeda).length);
  expect(document.querySelectorAll('.fr-beda').length).toBeGreaterThan(0);
});
