<script lang="ts">
  import '../../../../packages/faraid-ui/src/lib/gaya.css';
  import { onMount } from 'svelte';
  import { Button } from '@cecepazhar/caui';
  import { aturAi, statusAi, type PengaturanAi, type StatusAi, type SumberAi } from '$lib/faraid/mesin-tauri';

  const SUMBER: [SumberAi, string, string][] = [
    ['gateway', 'Kredit CAFaraid', 'Paling mudah. Perlu akun dan saldo kredit.'],
    ['byok', 'Kunci AI milik sendiri', 'Untuk yang sudah punya akun di penyedia AI. Biaya langsung ke penyedia itu.'],
    ['lokal', 'AI di komputer ini', 'Untuk yang sudah menjalankan model sendiri, misalnya dengan Ollama. Data tidak keluar dari komputer.']
  ];
  const CONTOH = { byok: 'https://…/v1', lokal: 'http://localhost:11434/v1' };
  let status = $state<StatusAi | null>(null);
  let isi = $state<PengaturanAi>({ sumber: null, dewasa: false, byok: { alamat: '', model: '' }, lokal: { alamat: '', model: '' } });
  let kunci = $state('');
  let pesan = $state('');
  let galat = $state('');
  let sibuk = $state(false);

  async function kerjakan(kerja: () => Promise<StatusAi>, selesai: string) {
    if (sibuk) return;
    sibuk = true;
    pesan = galat = '';
    try {
      const baru = await kerja();
      status = baru;
      // From the plain answer: `status` is a proxy, which structuredClone refuses.
      isi = structuredClone(baru.pengaturan);
      kunci = '';
      pesan = selesai;
    } catch (e) {
      galat = e instanceof Error ? e.message : String(e);
    } finally {
      sibuk = false;
    }
  }
  onMount(() => void kerjakan(statusAi, ''));
  const simpan = () => kerjakan(() => aturAi($state.snapshot(isi), kunci || null), 'Pengaturan AI disimpan.');
  const hapusKunci = () => kerjakan(() => aturAi($state.snapshot(isi), ''), 'Kunci dihapus dari perangkat ini.');
</script>

<div class="fr fr-tumpuk" style="padding-inline:0" data-layar="ai">
  <form class="fr-panel fr-tumpuk" onsubmit={(e) => { e.preventDefault(); void simpan(); }}>
    <h2 style="margin:0">Bantuan AI</h2>
    <p>AI hanya menjelaskan hasil dan membaca cerita. Pembagian selalu dihitung oleh mesin hitung di perangkat ini. Teks yang dikirim selalu Anda lihat dan setujui dulu.</p>
    <fieldset class="fr-tumpuk" style="border:0;padding:0;margin:0">
      <legend class="fr-label">Sumber AI</legend>
      {#each SUMBER as [id, nama, ket] (id)}
        {@const mati = id === 'gateway' && !status?.gateway_ada}
        <label class="fr-baris" style="align-items:flex-start;flex-wrap:nowrap">
          <input type="radio" name="sumber" value={id} disabled={mati} bind:group={isi.sumber} />
          <span><strong>{nama}</strong><br /><span class="fr-samar">{mati ? 'Belum tersedia.' : ket}</span></span>
        </label>
      {/each}
    </fieldset>
    {#if isi.sumber === 'byok'}
      <div class="fr-isian"><label for="ai-alamat">Alamat API (bentuk OpenAI)</label><input id="ai-alamat" type="url" placeholder={CONTOH.byok} bind:value={isi.byok.alamat} /></div>
      <div class="fr-isian"><label for="ai-model">Nama model</label><input id="ai-model" autocomplete="off" bind:value={isi.byok.model} /></div>
      <div class="fr-isian">
        <label for="ai-kunci">Kunci API</label>
        <input id="ai-kunci" type="password" autocomplete="off" placeholder={status?.kunci_ada ? 'Sudah tersimpan. Isi hanya untuk mengganti.' : ''} bind:value={kunci} />
        <p class="fr-samar">Disimpan di database terenkripsi di perangkat ini. Terhapus sendiri bila alamatnya diganti.</p>
      </div>
      {#if status?.kunci_ada}<div><Button variant="ghost" class="fr-tombol" onclick={hapusKunci}>Hapus kunci</Button></div>{/if}
    {:else if isi.sumber === 'lokal'}
      <div class="fr-isian"><label for="ai-alamat">Alamat API di komputer ini</label><input id="ai-alamat" type="url" placeholder={CONTOH.lokal} bind:value={isi.lokal.alamat} /></div>
      <div class="fr-isian"><label for="ai-model">Nama model</label><input id="ai-model" autocomplete="off" bind:value={isi.lokal.model} /></div>
    {/if}
    <label class="fr-baris"><input type="checkbox" bind:checked={isi.dewasa} /> <span>Saya berusia 18 tahun ke atas.</span></label>
    <p role="status">{pesan}</p>
    {#if status?.kurang && status.pengaturan.sumber}<p>{status.kurang}</p>{/if}
    {#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}
    <div><Button type="submit" class="fr-tombol" loading={sibuk}>Simpan</Button></div>
  </form>
</div>
