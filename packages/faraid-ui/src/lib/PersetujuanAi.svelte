<script lang="ts">
  import { Button } from '@cecepazhar/caui';
  import Dialog from './Dialog.svelte';
  import type { SiapAi } from './jenis';
  let { siap, dewasa, sibuk, galat, ontutup, onsetuju }: {
    siap: SiapAi | null;
    dewasa: boolean;
    sibuk: boolean;
    galat: string;
    ontutup: () => void;
    onsetuju: () => void;
  } = $props();
  let nyatakan = $state(false);
</script>

<Dialog buka={siap !== null} judul="Periksa sebelum dikirim" {ontutup}>
  {#if siap}
    <form class="fr-tumpuk" data-uji="persetujuan-ai" onsubmit={(e) => { e.preventDefault(); if (dewasa || nyatakan) onsetuju(); }}>
      <p>Teks di bawah ini, dan hanya ini, akan dikirim ke <strong>{siap.kepada}</strong>.</p>
      <pre class="fr-kirim" tabindex="-1">{siap.teks}</pre>
      {#if siap.kredit_tertinggi !== null}
        <p>Biaya paling banyak <strong>{siap.kredit_tertinggi} kredit</strong>. Saldo Anda {siap.saldo} kredit. Bila gagal, kredit tidak dipotong.</p>
      {/if}
      {#if !dewasa}
        <label class="fr-baris"><input type="checkbox" bind:checked={nyatakan} /> <span>Saya berusia 18 tahun ke atas.</span></label>
      {/if}
      {#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}
      <div class="fr-baris">
        <Button type="submit" class="fr-tombol" loading={sibuk} disabled={!dewasa && !nyatakan}>Setuju dan kirim</Button>
        <Button variant="outline" class="fr-tombol" onclick={ontutup}>Batal</Button>
      </div>
    </form>
  {/if}
</Dialog>
