import { expect, it } from 'vitest';
import { kalimat, panggil } from './galat';

it('mengubah galat backend menjadi kalimat', async () => {
  expect(kalimat({ code: 'FRD-PRO-001', message: 'pro: feature requires active Pro license' })).toContain('paket berbayar');
  expect(kalimat({ code: 'FRD-VALIDATION-000', message: 'validation: Nama lembaga belum diisi.' })).toBe('Nama lembaga belum diisi.');
  expect(kalimat({ code: 'FRD-PRO-001' }, { 'FRD-PRO-001': 'Batas kasus.' })).toBe('Batas kasus.');
  await expect(panggil(Promise.reject({ code: 'X', message: 'database: Rusak.' }))).rejects.toThrow('Rusak.');
});
