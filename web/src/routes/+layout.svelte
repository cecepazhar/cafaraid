<script lang="ts">
  import '../app.css';
  let { children } = $props();
</script>

<svelte:head><title>CAFaraid: kalkulator waris Islam</title></svelte:head>
<main>{@render children()}</main>
