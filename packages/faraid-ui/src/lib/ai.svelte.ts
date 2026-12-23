import type { SiapAi } from './jenis';
import { pesanGalat, type Layanan } from './mesin';

/** Prepare, show, agree, send. Both AI features share these steps, so neither can skip one. */
export class AlurAi<T> {
  siap = $state<SiapAi | null>(null);
  dewasa = $state(false);
  sibuk = $state(false);
  galat = $state('');
  /** Set when something in the settings is missing. */
  kurang = $state('');
  hasil = $state<T | null>(null);
  #kunci = '';

  constructor(
    private ai: NonNullable<Layanan['ai']>,
    private kirim: (teks: string, kunci: string) => Promise<T>
  ) {}

  async siapkan(buat: () => Promise<SiapAi>) {
    await this.#kerja(async () => {
      const s = await this.ai.status();
      this.kurang = s.kurang ?? '';
      if (s.kurang) return;
      this.dewasa = s.dewasa;
      this.siap = await buat();
      this.#kunci = crypto.randomUUID();
    });
  }

  async setuju() {
    const siap = this.siap;
    if (!siap) return;
    await this.#kerja(async () => {
      if (!this.dewasa) {
        await this.ai.nyatakanDewasa();
        this.dewasa = true;
      }
      const hasil = await this.kirim(siap.teks, this.#kunci);
      // Closing the dialog while waiting means the answer is no longer wanted.
      if (this.siap !== siap) return;
      this.hasil = hasil;
      this.siap = null;
    });
  }

  async #kerja(kerja: () => Promise<void>) {
    if (this.sibuk) return;
    this.sibuk = true;
    this.galat = '';
    try {
      await kerja();
    } catch (e) {
      this.galat = pesanGalat(e);
    } finally {
      this.sibuk = false;
    }
  }
}
