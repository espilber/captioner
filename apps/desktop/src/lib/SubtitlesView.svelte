<script lang="ts">
  import { onMount } from "svelte";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    cancelTranscription,
    downloadModel,
    fontPath,
    modelStatus,
    transcribeProject,
    videoUrl,
  } from "../lib/api";
  import { canvasSize, cropGeometry } from "../lib/geometry";
  import { FONTS } from "../lib/types";
  import type {
    CaptionerFont,
    ModelProgress,
    ModelStatus,
    ProjectView,
    TranscribeProgress,
  } from "../lib/types";
  import {
    isPunctuation,
    parseTimecode,
    redistributeWords,
    retimeWords,
    timecode,
    wordsMatch,
  } from "../lib/subtitle";

  let {
    project,
    onchange,
  }: { project: ProjectView; onchange: () => void } = $props();

  let model = $state<ModelStatus | null>(null);
  let modelProgress = $state<ModelProgress | null>(null);
  let transcribeProgress = $state<TranscribeProgress | null>(null);
  let downloading = $state(false);
  let transcribing = $state(false);
  let error = $state<string | null>(null);
  let language = $state("es");
  let videoEl = $state<HTMLVideoElement | null>(null);
  let stops: (() => void)[] = [];
  let playerAreaW = $state(0);
  let playerAreaH = $state(0);
  let playing = $state(false);
  let currentTime = $state(0);
  let duration = $state(0);
  let fontFamily = $state("system-ui");
  const loadedFonts = new Set<string>();

  const cues = $derived(project.document.subtitles.cues);
  const hasCues = $derived(cues.length > 0);
  const modelName = $derived(
    model?.path.split(/[\\/]/).pop() ?? "Large v3 Turbo",
  );
  const subtitleStyle = $derived(project.document.subtitles);
  const info = $derived(project.info);
  const frame = $derived(project.document.frame);
  const canvas = $derived(canvasSize(frame.format));
  const geometry = $derived(
    info
      ? cropGeometry(
          { width: info.width, height: info.height },
          canvas,
          frame.zoom,
          { x: frame.centerX, y: frame.centerY },
        )
      : null,
  );
  const preview = $derived.by(() => {
    if (!geometry) return { width: 0, height: 0, factor: 1 };
    const aspect = canvas.width / canvas.height;
    const maxW = Math.max(playerAreaW - 32, 0);
    const maxH = Math.max(playerAreaH - 88, 0);
    const width = Math.max(0, Math.min(maxW, maxH * aspect));
    return { width, height: width / aspect, factor: width / canvas.width };
  });
  const videoStyle = $derived.by(() => {
    if (!geometry || preview.width === 0) return "display:none";
    const width = geometry.displaySize.width * preview.factor;
    const height = geometry.displaySize.height * preview.factor;
    const left =
      preview.width / 2 +
      geometry.videoOffset.width * preview.factor -
      width / 2;
    const top =
      preview.height / 2 +
      geometry.videoOffset.height * preview.factor -
      height / 2;
    return `width:${width}px;height:${height}px;left:${left}px;top:${top}px`;
  });
  const activeCue = $derived(
    cues.find(
      (cue) => currentTime >= cue.start && currentTime < cue.end,
    ) ?? null,
  );
  const activeCueWords = $derived.by(() => {
    const cue = activeCue;
    if (!cue) return [];
    return cue.words.length
      ? cue.words
      : redistributeWords(cue.text, cue.start, cue.end);
  });
  const activeWordIndex = $derived.by(() => {
    const words = activeCueWords;
    if (words.length === 0) return -1;
    const inside = words.findIndex(
      (word) => currentTime >= word.start && currentTime < word.end,
    );
    if (inside >= 0) return inside;
    if (currentTime < words[0].start) return 0;
    const last = words[words.length - 1];
    if (currentTime >= last.end) return words.length - 1;
    let best = 0;
    let distance = Infinity;
    words.forEach((word, index) => {
      const candidate = Math.abs(word.start - currentTime);
      if (candidate < distance) {
        distance = candidate;
        best = index;
      }
    });
    return best;
  });
  const previewFont = $derived(
    (subtitleStyle.size * preview.height) / 896,
  );
  const previewMargin = $derived(
    (subtitleStyle.marginPercent * preview.height) / 100,
  );

  $effect(() => {
    const font = project.document.subtitles.font;
    void ensureFont(font);
  });

  onMount(() => {
    void refreshModel();
    let active = true;
    void listen<ModelProgress>("model-progress", (event) => {
      if (active) modelProgress = event.payload;
    }).then((stop) => {
      stops.push(stop);
      if (!active) stop();
    });
    void listen<TranscribeProgress>("transcribe-progress", (event) => {
      if (active) transcribeProgress = event.payload;
    }).then((stop) => {
      stops.push(stop);
      if (!active) stop();
    });
    return () => {
      active = false;
      stops.forEach((stop) => stop());
    };
  });

  async function refreshModel() {
    try {
      model = await modelStatus();
    } catch (cause) {
      error = String(cause);
    }
  }

  async function download() {
    error = null;
    downloading = true;
    modelProgress = { received: 0, total: 0, percent: 0 };
    try {
      model = await downloadModel();
    } catch (cause) {
      error = String(cause);
    } finally {
      downloading = false;
      modelProgress = null;
    }
  }

  async function transcribe() {
    if (
      hasCues &&
      !window.confirm("Se reemplazarán los subtítulos actuales. ¿Continuar?")
    ) {
      return;
    }
    error = null;
    transcribing = true;
    transcribeProgress = { percent: 0, stage: "loading" };
    try {
      const result = await transcribeProject(
        project.folder,
        language === "auto" ? null : language,
      );
      project.document = result.document;
      onchange();
    } catch (cause) {
      const message = String(cause);
      if (!message.toLowerCase().includes("cancelada")) error = message;
    } finally {
      transcribing = false;
      transcribeProgress = null;
    }
  }

  async function cancel() {
    await cancelTranscription();
  }

  async function ensureFont(font: CaptionerFont) {
    if (loadedFonts.has(font)) {
      fontFamily = `Captioner-${font}`;
      return;
    }
    try {
      const path = await fontPath(font);
      const family = `Captioner-${font}`;
      const face = new FontFace(family, `url("${convertFileSrc(path)}")`);
      await face.load();
      document.fonts.add(face);
      loadedFonts.add(font);
      fontFamily = family;
    } catch {
      fontFamily = "system-ui";
    }
  }

  function togglePlay() {
    if (!videoEl) return;
    if (videoEl.paused) {
      void videoEl.play();
    } else {
      videoEl.pause();
    }
  }

  function seek(seconds: number) {
    if (videoEl) {
      videoEl.pause();
      videoEl.currentTime = Math.max(0, seconds);
      currentTime = videoEl.currentTime;
    }
  }

  function onSeek(event: Event) {
    if (!videoEl) return;
    const value = Number((event.currentTarget as HTMLInputElement).value);
    videoEl.currentTime = value;
    currentTime = value;
  }

  function clock(seconds: number) {
    const total = Math.floor(Number.isFinite(seconds) ? seconds : 0);
    return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
  }

  function updateText(index: number, value: string) {
    const cue = project.document.subtitles.cues[index];
    if (!cue) return;
    cue.text = value;
    if (!wordsMatch(cue.words, value)) {
      cue.words = redistributeWords(value, cue.start, cue.end);
    }
    onchange();
  }

  function updateTime(index: number, field: "start" | "end", value: string) {
    const cue = project.document.subtitles.cues[index];
    const parsed = parseTimecode(value);
    if (!cue || parsed === null) return;
    const oldStart = cue.start;
    const oldEnd = cue.end;
    if (field === "start") {
      cue.start = Math.min(parsed, cue.end - 0.05);
    } else {
      cue.end = Math.max(parsed, cue.start + 0.05);
    }
    cue.words = retimeWords(cue.words, oldStart, oldEnd, cue.start, cue.end);
    onchange();
  }

  function addCue() {
    const start = cues.length
      ? cues[cues.length - 1].end + 0.1
      : Math.max(0, videoEl?.currentTime ?? 0);
    const end = start + 2;
    const text = "Nuevo subtítulo";
    project.document.subtitles.cues = [
      ...cues,
      {
        id: crypto.randomUUID(),
        start,
        end,
        text,
        words: redistributeWords(text, start, end),
      },
    ];
    onchange();
  }

  function removeCue(index: number) {
    project.document.subtitles.cues = cues.filter((_, position) => position !== index);
    onchange();
  }

  function setSize(value: number) {
    project.document.subtitles.size = Math.min(Math.max(value, 8), 120);
    onchange();
  }

  function setMargin(value: number) {
    project.document.subtitles.marginPercent = Math.min(Math.max(value, 0), 50);
    onchange();
  }

  function setFont(value: string) {
    project.document.subtitles.font = value as CaptionerFont;
    onchange();
  }

  function sizeText(bytes: number) {
    if (bytes > 1_073_741_824) return `${(bytes / 1_073_741_824).toFixed(2)} GB`;
    return `${(bytes / 1_048_576).toFixed(0)} MB`;
  }

  function stageText() {
    if (!transcribeProgress) return "";
    if (transcribeProgress.stage === "loading") return "Cargando el modelo…";
    if (transcribeProgress.stage === "cancelled") return "Cancelando…";
    return `Transcribiendo… ${Math.round(transcribeProgress.percent)}%`;
  }
</script>

{#if !hasCues}
  <div class="subs-empty">
    <div class="subs-card">
      <h1>Subtítulos</h1>
      <p>
        Transcribe el audio en local con Whisper. El modelo se descarga una vez y
        se guarda fuera de la app.
      </p>

      <div class="model-row">
        <div>
          <span class="model-name">{modelName}</span>
          <span class="model-detail">
            {#if model?.exists}
              Listo · {sizeText(model.size)}
            {:else if model}
              No descargado · {sizeText(model.size || 574_041_195)}
            {:else}
              Comprobando…
            {/if}
          </span>
        </div>
        {#if model && !model.exists}
          <button class="primary" disabled={downloading} onclick={download}>
            {downloading ? "Descargando…" : "Descargar modelo"}
          </button>
        {/if}
      </div>

      {#if modelProgress}
        <div class="bar"><span style:width={`${modelProgress.percent}%`}></span></div>
        <p class="hint">
          {sizeText(modelProgress.received)} de {sizeText(modelProgress.total || 574_041_195)}
        </p>
      {/if}

      <label class="field">
        <span>Idioma del audio</span>
        <select bind:value={language}>
          <option value="es">Español</option>
          <option value="auto">Detección automática</option>
          <option value="en">Inglés</option>
          <option value="fr">Francés</option>
          <option value="de">Alemán</option>
          <option value="it">Italiano</option>
          <option value="pt">Portugués</option>
        </select>
      </label>

      {#if transcribeProgress}
        <div class="progress-block">
          <div class="progress-head">
            <span>{stageText()}</span>
            <strong>{Math.round(transcribeProgress.percent)}%</strong>
          </div>
          <div class="bar">
            <span style:width={`${transcribeProgress.percent}%`}></span>
          </div>
          <div class="progress-foot">
            <span>El audio no sale del equipo.</span>
            <button onclick={cancel}>Cancelar</button>
          </div>
        </div>
      {:else}
        <button
          class="primary big"
          disabled={!model?.exists || transcribing}
          onclick={transcribe}
        >
          Transcribir audio
        </button>
      {/if}
      {#if error}<p class="error">{error}</p>{/if}
      {#if model && !model.managed}
        <p class="hint">Usando un modelo local de la variable de entorno.</p>
      {/if}
    </div>
  </div>
{:else}
  <div class="subs-view">
    <div class="subs-main">
      <div
        class="subs-video"
        bind:clientWidth={playerAreaW}
        bind:clientHeight={playerAreaH}
      >
        {#if info}
          <div
            class="subs-canvas"
            style:width={`${preview.width}px`}
            style:height={`${preview.height}px`}
            role="button"
            tabindex="0"
            aria-label="Previsualización de subtítulos"
            onclick={togglePlay}
            onkeydown={(event) => {
              if (event.key === " " || event.key === "Enter") {
                event.preventDefault();
                togglePlay();
              }
            }}
          >
            <!-- svelte-ignore a11y_media_has_caption -->
            <video
              bind:this={videoEl}
              src={videoUrl(project.videoPath)}
              preload="metadata"
              playsinline
              style={videoStyle}
              onloadedmetadata={() => {
                duration = videoEl?.duration ?? info.duration ?? 0;
                if (videoEl) {
                  videoEl.currentTime = Math.min(0.05, duration / 2);
                  currentTime = videoEl.currentTime;
                }
              }}
              ontimeupdate={() => (currentTime = videoEl?.currentTime ?? 0)}
              onplay={() => (playing = true)}
              onpause={() => (playing = false)}
            ></video>
            {#if activeCue}
              <div
                class="subtitle-preview"
                style:bottom={`${previewMargin}px`}
                style:font-size={`${previewFont}px`}
                style:font-family={fontFamily}
                style:max-width={`${preview.width * 0.88}px`}
              >
                {#each activeCueWords as word, index}
                  {#if index > 0 && !isPunctuation(word.text)}{" "}{/if}<span
                    class:active={index === activeWordIndex}>{word.text}</span
                  >
                {/each}
              </div>
            {/if}
          </div>
          <div class="subs-controls">
            <button
              class="play-button"
              aria-label={playing ? "Pausar" : "Reproducir"}
              title={playing ? "Pausar" : "Reproducir"}
              onclick={togglePlay}
            >
              {#if playing}
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <rect x="6" y="5" width="4" height="14" rx="1"></rect>
                  <rect x="14" y="5" width="4" height="14" rx="1"></rect>
                </svg>
              {:else}
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M8 5.5v13l11-6.5z"></path>
                </svg>
              {/if}
            </button>
            <input
              type="range"
              min="0"
              max={Math.max(duration, 0.01)}
              step="0.01"
              value={currentTime}
              aria-label="Posición del vídeo"
              oninput={onSeek}
            />
            <span>{clock(currentTime)} / {clock(duration)}</span>
          </div>
        {:else}
          <p class="missing">No se encuentra el vídeo de este proyecto.</p>
        {/if}
      </div>

      <div class="cue-list">
        {#each cues as cue, index (cue.id)}
          <div
            class="cue"
            role="button"
            tabindex="0"
            onclick={() => seek(cue.start)}
            onkeydown={(event) => {
              if (event.key === "Enter") seek(cue.start);
            }}
          >
            <div class="cue-head">
              <span class="cue-number">{index + 1}</span>
              <input
                class="tc"
                value={timecode(cue.start)}
                onchange={(event) =>
                  updateTime(index, "start", event.currentTarget.value)}
              />
              <span class="dash">–</span>
              <input
                class="tc"
                value={timecode(cue.end)}
                onchange={(event) =>
                  updateTime(index, "end", event.currentTarget.value)}
              />
              <button
                class="remove"
                title="Eliminar tramo"
                onclick={(event) => {
                  event.stopPropagation();
                  removeCue(index);
                }}>×</button
              >
            </div>
            <textarea
              rows="2"
              value={cue.text}
              oninput={(event) => updateText(index, event.currentTarget.value)}
              onclick={(event) => event.stopPropagation()}
            ></textarea>
          </div>
        {/each}
        <button class="add" onclick={addCue}>+ Añadir tramo</button>
      </div>
    </div>

    <aside class="subs-side">
      <section>
        <h2>Estilo</h2>
        <label class="field">
          <span>Fuente</span>
          <select value={subtitleStyle.font} onchange={(event) => setFont(event.currentTarget.value)}>
            {#each FONTS as font (font.id)}
              <option value={font.id}>{font.title}</option>
            {/each}
          </select>
        </label>
        <label class="slider">
          <span>Tamaño</span>
          <strong>{subtitleStyle.size}</strong>
          <input
            type="range"
            min="16"
            max="72"
            step="1"
            value={subtitleStyle.size}
            oninput={(event) => setSize(Number(event.currentTarget.value))}
          />
        </label>
        <label class="slider">
          <span>Margen inferior</span>
          <strong>{subtitleStyle.marginPercent}%</strong>
          <input
            type="range"
            min="0"
            max="40"
            step="1"
            value={subtitleStyle.marginPercent}
            oninput={(event) => setMargin(Number(event.currentTarget.value))}
          />
        </label>
      </section>

      <section>
        <h2>Transcripción</h2>
        <label class="field">
          <span>Idioma</span>
          <select bind:value={language}>
            <option value="es">Español</option>
            <option value="auto">Detección automática</option>
            <option value="en">Inglés</option>
            <option value="fr">Francés</option>
            <option value="de">Alemán</option>
            <option value="it">Italiano</option>
            <option value="pt">Portugués</option>
          </select>
        </label>
        {#if transcribeProgress}
          <div class="bar">
            <span style:width={`${transcribeProgress.percent}%`}></span>
          </div>
          <div class="progress-foot">
            <span>{stageText()}</span>
            <button onclick={cancel}>Cancelar</button>
          </div>
        {:else}
          <button class="wide" disabled={transcribing} onclick={transcribe}>
            Volver a transcribir
          </button>
        {/if}
        {#if error}<p class="error">{error}</p>{/if}
        <p class="hint">
          {cues.length} tramos · {cues.reduce((total, cue) => total + cue.words.length, 0)} palabras
        </p>
      </section>

      <section>
        <h2>Modelo</h2>
        <p class="path">{model?.path ?? "—"}</p>
        {#if model?.exists}
          <p class="hint">{sizeText(model.size)} en disco</p>
        {/if}
      </section>
    </aside>
  </div>
{/if}