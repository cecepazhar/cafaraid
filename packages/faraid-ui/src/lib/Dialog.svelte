<script lang="ts">
  // The browser's own dialog: focus stays inside, Escape closes it, focus returns afterwards.
  // CAUI's Modal has an unreadable title in the light theme and an English close label.
  import type { Snippet } from 'svelte';
  import { uid } from './uid';
  let { buka, judul, ontutup, children }: { buka: boolean; judul: string; ontutup: () => void; children: Snippet } = $props();
  const id = uid('dialog');
  // A file input inside the dialog fires `cancel` too, and that one bubbles up to here.
  function batal(e: Event) {
    if (e.target !== e.currentTarget) return;
    e.preventDefault();
    ontutup();
  }
  const tampilkan = (el: HTMLDialogElement) => {
    el.showModal();
    return { destroy: () => el.close() };
  };
</script>

{#if buka}
  <dialog use:tampilkan class="fr-dialog" aria-labelledby={id} oncancel={batal}>
    <div class="fr fr-tumpuk" style="padding:0">
      <div class="fr-baris fr-kepala">
        <h2 {id} style="margin:0">{judul}</h2>
        <button type="button" class="fr-ubah" onclick={ontutup}>Tutup</button>
      </div>
      {@render children()}
    </div>
  </dialog>
{/if}
