<script lang="ts">
  let {
    busy,
    error,
    onpick,
  }: { busy: boolean; error: string | null; onpick: () => void } = $props();
</script>

<div class="import-view">
  <div class="import-card">
    <span class="badge" aria-hidden="true"></span>
    <h1>Importar un vídeo</h1>
    <p>
      Elige un vídeo local. Captioner crea un proyecto con su copia y guarda el
      encuadre y los subtítulos en la misma carpeta.
    </p>
    <button class="primary" disabled={busy} onclick={onpick}>
      {busy ? "Preparando el proyecto…" : "Elegir vídeo…"}
    </button>
    {#if error}
      <p class="error">{error}</p>
    {/if}
    <p class="hint">
      MP4, MOV, M4V, MKV o WebM. La transcripción y la exportación llegan en las
      siguientes fases.
    </p>
  </div>
</div>