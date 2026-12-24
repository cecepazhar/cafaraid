import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';

const panggilan: unknown[][] = [];
const dasar = { sumber: null, dewasa: false, byok: { alamat: '', model: '' }, lokal: { alamat: '', model: '' } };
vi.mock('$lib/faraid/mesin-tauri', () => ({
  statusAi: async () => ({ pengaturan: dasar, gateway_ada: false, kunci_ada: false, kurang: 'Pilih sumber AI.' }),
  aturAi: async (p: typeof dasar, kunci: string | null) => {
    panggilan.push([p, kunci]);
    return { pengaturan: p, gateway_ada: false, kunci_ada: kunci !== null, kurang: null };
  }
}));
import AiSaya from './AiSaya.svelte';

afterEach(cleanup);

it('menyimpan sumber AI sendiri, tidak menampilkan kunci lagi, dan gateway mati bila belum ada', async () => {
  render(AiSaya);
  const gateway = (await screen.findByLabelText(/Kredit CAFaraid/)) as HTMLInputElement;
  expect(gateway.disabled).toBe(true);
  await vi.waitFor(() => expect(screen.queryByRole('alert')).toBeNull());
  await fireEvent.click(screen.getByLabelText(/Kunci AI milik sendiri/));
  await fireEvent.input(await screen.findByLabelText('Alamat API (bentuk OpenAI)'), { target: { value: 'https://ai.test/v1' } });
  await fireEvent.input(screen.getByLabelText('Nama model'), { target: { value: 'uji' } });
  await fireEvent.input(screen.getByLabelText('Kunci API'), { target: { value: 'rahasia-uji' } });
  await fireEvent.click(screen.getByRole('button', { name: 'Simpan' }));
  await screen.findByText('Pengaturan AI disimpan.');
  expect(screen.queryByRole('alert')).toBeNull();
  expect(panggilan).toEqual([[{ ...dasar, sumber: 'byok', byok: { alamat: 'https://ai.test/v1', model: 'uji' } }, 'rahasia-uji']]);
  expect((screen.getByLabelText('Kunci API') as HTMLInputElement).value).toBe('');
});
