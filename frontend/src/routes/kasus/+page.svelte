<script lang="ts">
  import { goto } from '$app/navigation';
  import { Wizard } from '$faraid';
  import { layananDokumen, mesinTauri, simpananTauri } from '$lib/faraid/mesin-tauri';

  const dokumen = layananDokumen(() => void goto('/settings?tab=subscription'));
</script>

<Wizard mesin={mesinTauri} simpanan={simpananTauri} layanan={{ dokumen }} />
