<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import {
    cancelExport,
    exportProject,
    revealExport,
  } from "../lib/api";
  import type {
    ExportProgress,
    ExportResult,
    ExportQuality,
    ProjectView,
  } from "../lib/types";
  import { matchPreset, PRESETS } from "../lib/types";

  let {
    project,
    onchange,
    onsave,
  }: {
    project: ProjectView;
    onchange: () => void;
    onsave: () => Promise<void>;
  } = $props();

  let width = $state(project.document.export.width);
  let quality = $state<ExportQuality>(project.document.export.quality);
  let poster = $state(project.document.export.poster);
  let burn = $state(
    project.document.subtitles.included && project.document.subtitles.cues.length > 0,
  );
  let preset = $state(
    matchPreset(project.document.frame.format, width, quality),
  );
  let exporting = $state(false);
  let progress = $state<ExportProgress | null>(null);
  let result = $state<ExportResult | null>(null);
  let error = $state<string | null>(null);
  let unlisten: (() => void) | undefined;

  const hasCues = $derived(project.document.subtitles.cues.length > 0);

  onMount(() => {
    let active = true;
    void listen<ExportProgress>("export-progress", (event) => {
      if (active) progress = event.payload;
    }).then((stop) => {
      unlisten = stop;
      if (!active) stop();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  });

  function apply(field: "width" | "quality" | "poster" | "burn", value: unknown) {
    if (field === "width") {
      width = Number(value);
      project.document.export.width = width;
    } else if (field === "quality") {
      quality = value as ExportQuality;
      project.document.export.quality = quality;
    } else if (field === "poster") {
      poster = Boolean(value);
      project.document.export.poster = poster;
    } else {
      burn = Boolean(value);
      project.document.subtitles.included = burn;
    }
    preset = matchPreset(project.document.frame.format, width, quality);
    onchange();
  }

  function choosePreset(id: string) {
    if (id === "custom") return;
    const found = PRESETS.find((entry) => entry.id === id);
    if (!found) return;
    project.document.frame.format = found.format;
    project.document.export.width = found.width;
    project.document.export.quality = found.quality;
    width = found.width;
    quality = found.quality;
    preset = found.id;
    onchange();
  }

  async function start() {
    error = null;
    result = null;
    exporting = true;
    progress = { stage: "video", percent: 0, seconds: 0, speed: null };
    try {
      await onsave();
      result = await exportProject(project.folder, project.document);
    } catch (cause) {
      const message = String(cause);
      if (!message.toLowerCase().includes("cancelada")) error = message;
    } finally {
      exporting = false;
    }
  }

  async function cancel() {
    await cancelExport();
  }

  function sizeText(bytes: number) {
    return `${(bytes / 1_048_576).toFixed(1)} MB`;
  }

  function time(seconds: number) {
    const total = Math.floor(seconds);
    return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
  }
</script>

<div class="export-view">
  <div class="export-main">
    <div class="export-card">
      <h1>Exportar</h1>
      <p class="subtitle">
        {project.document.frame.format} · {width}p · {quality === "high" ? "Alta" : "Baja"}
      </p>

      <div class="export-preview">
        <span class="export-shape" style:aspect-ratio={project.document.frame.format.replace(":", "/")}></span>
        <div class="export-facts">
          <div><span>Formato</span><strong>{project.document.frame.format}</strong></div>
          <div><span>Salida</span><strong>{width} px de ancho</strong></div>
          <div><span>Duración</span><strong>{time(project.info?.duration ?? 0)}</strong></div>
          <div><span>Audio</span><strong>{project.info?.hasAudio ? "AAC" : "Sin audio"}</strong></div>
        </div>
      </div>

      {#if exporting}
        <div class="progress-block">
          <div class="progress-head">
            <span>{progress?.stage === "poster" ? "Generando póster…" : "Exportando vídeo…"}</span>
            <strong>{Math.round(progress?.percent ?? 0)}%</strong>
          </div>
          <div class="bar"><span style:width={`${progress?.percent ?? 0}%`}></span></div>
          <div class="progress-foot">
            <span>{time(progress?.seconds ?? 0)} de {time(project.info?.duration ?? 0)}</span>
            <button onclick={cancel}>Cancelar</button>
          </div>
        </div>
      {:else}
        <button class="primary big" onclick={start}>Exportar MP4</button>
      {/if}

      {#if result}
        <div class="result">
          <strong>Exportación terminada</strong>
          <p>{result.videoPath}</p>
          {#if result.posterPath}<p>Póster: {result.posterPath}</p>{/if}
          {#if result.warning}<p class="error">{result.warning}</p>{/if}
          <button onclick={() => revealExport(result.videoPath)}>Mostrar en Finder</button>
        </div>
      {/if}
      {#if error}<p class="error">{error}</p>{/if}
    </div>
  </div>

  <aside class="export-side">
    <section>
      <h2>Preset</h2>
      <select value={preset} onchange={(event) => choosePreset(event.currentTarget.value)}>
        <option value="custom">Personalizado</option>
        {#each PRESETS as item (item.id)}
          <option value={item.id}>{item.title}</option>
        {/each}
      </select>
      <p class="hint">Cambiar formato, ancho o calidad pasa a «Personalizado».</p>
    </section>

    <section>
      <h2>Resolución</h2>
      <div class="segmented">
        {#each [1080, 720, 640] as value}
          <button class:active={width === value} onclick={() => apply("width", value)}>
            {value}
          </button>
        {/each}
      </div>
    </section>

    <section>
      <h2>Calidad</h2>
      <div class="segmented">
        <button class:active={quality === "high"} onclick={() => apply("quality", "high")}>
          Alta
        </button>
        <button class:active={quality === "low"} onclick={() => apply("quality", "low")}>
          Baja
        </button>
      </div>
    </section>

    <section>
      <h2>Opciones</h2>
      <label class="check">
        <input
          type="checkbox"
          checked={burn}
          disabled={!hasCues}
          onchange={(event) => apply("burn", event.currentTarget.checked)}
        />
        Quemar subtítulos
      </label>
      {#if !hasCues}<p class="hint">Aún no hay subtítulos: llegan en la fase 4.</p>{/if}
      <label class="check">
        <input
          type="checkbox"
          checked={poster}
          onchange={(event) => apply("poster", event.currentTarget.checked)}
        />
        Guardar póster JPEG
      </label>
    </section>

    <section>
      <h2>Destino</h2>
      <p class="path">{project.folder}/export</p>
    </section>
  </aside>
</div>