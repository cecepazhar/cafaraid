<script lang="ts">
  import { Button } from '@cecepazhar/caui';
  import PersetujuanAi from './PersetujuanAi.svelte';
  import { AlurAi } from './ai.svelte';
  import type { Kasus, Penjelasan } from './jenis';
  import type { Layanan } from './mesin';
  let { kasus, ai }: { kasus: Kasus; ai: NonNullable<Layanan['ai']> } = $props();
  const salinan = () => $state.snapshot(kasus) as Kasus;
  // svelte-ignore state_referenced_locally
  const alur = new AlurAi<Penjelasan>(ai, (teks, kunci) => ai.jelaskan(salinan(), teks, kunci));
</script>

<section class="fr-panel fr-tumpuk" style="margin-top:1rem" data-uji="jelaskan-ai">
  <h2 style="margin:0">Penjelasan dengan bahasa sehari-hari</h2>
  {#if alur.hasil}
    <p class="fr-samar">Dibuat oleh AI, bisa keliru. Pecahan dan aturannya sudah dicocokkan dengan mesin hitung.</p>
    <p>{alur.hasil.ringkasan}</p>
    {#each alur.hasil.penerima as o (o.label)}
      <div><h3>{o.label}: {o.pecahan}</h3><p>{o.penjelasan}</p></div>
    {/each}
  {:else}
    <div class="fr-baris">
      <Button size="lg" variant="outline" class="fr-tombol" loading={alur.sibuk && !alur.siap} onclick={() => alur.siapkan(() => ai.siapkanJelaskan(salinan()))}>Jelaskan dengan AI</Button>
      {#if alur.kurang}<Button size="lg" variant="ghost" class="fr-tombol" onclick={ai.bukaPengaturan}>Buka Pengaturan</Button>{/if}
    </div>
  {/if}
  {#if alur.kurang}<p role="status">{alur.kurang}</p>{/if}
  {#if alur.galat && !alur.siap}<p class="fr-galat" role="alert">{alur.galat}</p>{/if}
</section>
<PersetujuanAi siap={alur.siap} dewasa={alur.dewasa} sibuk={alur.sibuk} galat={alur.galat} ontutup={() => (alur.siap = null)} onsetuju={() => alur.setuju()} />
