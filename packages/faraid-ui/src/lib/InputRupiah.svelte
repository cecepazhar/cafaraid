<script lang="ts">
  import { angka, bacaRupiah, terbilang } from './rupiah';
  import { uid } from './uid';
  let { label, nilai, onubah, keterangan = '', sah = $bindable(true) }: {
    label: string;
    nilai: number;
    onubah: (n: number) => void;
    keterangan?: string;
    /** False while the text cannot be read as an amount. */
    sah?: boolean;
  } = $props();
  const id = uid('rupiah');
  const tampil = (n: number) => (n > 0 ? angka(n) : '');
  let teks = $state('');
  // Last value this field reported. The text is rewritten only when the value changes elsewhere.
  let terkirim: number | null = null;
  $effect.pre(() => {
    if (nilai === terkirim) return;
    terkirim = nilai;
    teks = tampil(nilai);
  });

  function ketik(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const n = el.value.trim() === '' ? 0 : bacaRupiah(el.value);
    sah = n !== null;
    teks = el.value;
    if (n === null) return;
    // Regroup plain digits while typing; leave "250 juta" and "1,5" alone.
    if (/^[\d.]+$/.test(el.value) && n > 0) {
      const digitKanan = el.value.slice(el.selectionStart ?? el.value.length).replace(/\D/g, '').length;
      teks = angka(n);
      el.value = teks;
      let posisi = teks.length;
      for (let sisa = digitKanan; sisa > 0 && posisi > 0; posisi--) if (/\d/.test(teks[posisi - 1]!)) sisa--;
      el.setSelectionRange(posisi, posisi);
    }
    terkirim = n;
    onubah(n);
  }

  function selesai() {
    if (sah) teks = tampil(nilai);
  }
</script>

<div class="fr-isian">
  <label for={id}>{label}</label>
  <input
    {id}
    inputmode="text"
    autocomplete="off"
    placeholder="Contoh: 250 juta"
    value={teks}
    aria-invalid={!sah}
    aria-describedby={`${id}-baca`}
    oninput={ketik}
    onblur={selesai}
  />
  <span id={`${id}-baca`} class="fr-kecil" class:fr-samar={sah} class:fr-galat={!sah}>
    {#if !sah}Nominal belum terbaca. Tulis angka saja, atau seperti "250 juta" dan "1,5 miliar".
    {:else if nilai > 0}{terbilang(nilai)}
    {:else}{keterangan}{/if}
  </span>
</div>
