<script lang="ts">
  import { videoUrl } from "../lib/api";
  import { canvasSize, cropGeometry, dragCenter } from "../lib/geometry";
  import type { ProjectView } from "../lib/types";
  import { FORMATS } from "../lib/types";

  let { project, onchange }: { project: ProjectView; onchange: () => void } = $props();

  let wrapW = $state(0);
  let wrapH = $state(0);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let playing = $state(false);
  let currentTime = $state(0);
  let dragging = $state<{
    x: number;
    y: number;
    center: { x: number; y: number };
    geometry: ReturnType<typeof cropGeometry>;
  } | null>(null);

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
  const display = $derived.by(() => {
    if (!geometry) return { width: 0, height: 0, factor: 1 };
    const maxW = Math.max(wrapW - 48, 0);
    const maxH = Math.max(wrapH - 48, 0);
    const aspect = canvas.width / canvas.height;
    const width = Math.max(0, Math.min(maxW, maxH * aspect));
    return { width, height: width / aspect, factor: width / canvas.width };
  });
  const videoStyle = $derived.by(() => {
    if (!geometry || display.width === 0) return "display:none";
    const width = geometry.displaySize.width * display.factor;
    const height = geometry.displaySize.height * display.factor;
    const left =
      display.width / 2 +
      geometry.videoOffset.width * display.factor -
      width / 2;
    const top =
      display.height / 2 +
      geometry.videoOffset.height * display.factor -
      height / 2;
    return `width:${width}px;height:${height}px;left:${left}px;top:${top}px`;
  });

  function pointerDown(event: PointerEvent) {
    if (!geometry) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    dragging = {
      x: event.clientX,
      y: event.clientY,
      center: { x: frame.centerX, y: frame.centerY },
      geometry,
    };
  }

  function pointerMove(event: PointerEvent) {
    if (!dragging) return;
    const delta = {
      x: (event.clientX - dragging.x) / display.factor,
      y: (event.clientY - dragging.y) / display.factor,
    };
    const next = dragCenter(dragging.geometry, dragging.center, delta);
    project.document.frame.centerX = next.x;
    project.document.frame.centerY = next.y;
    onchange();
  }

  function pointerUp() {
    dragging = null;
    onchange();
  }

  function setFormat(format: (typeof FORMATS)[number]["id"]) {
    project.document.frame.format = format;
    onchange();
  }

  function setZoom(value: number) {
    project.document.frame.zoom = Math.min(Math.max(value, 1), 4);
    onchange();
  }

  function keyDown(event: KeyboardEvent) {
    if (!geometry) return;
    const step = event.shiftKey ? 40 : 10;
    const delta = { x: 0, y: 0 };
    if (event.key === "ArrowLeft") delta.x = step;
    else if (event.key === "ArrowRight") delta.x = -step;
    else if (event.key === "ArrowUp") delta.y = step;
    else if (event.key === "ArrowDown") delta.y = -step;
    else return;
    event.preventDefault();
    const next = dragCenter(geometry, { x: frame.centerX, y: frame.centerY }, delta);
    project.document.frame.centerX = next.x;
    project.document.frame.centerY = next.y;
    onchange();
  }

  function center() {
    project.document.frame.centerX = 0.5;
    project.document.frame.centerY = 0.5;
    onchange();
  }

  function togglePlay() {
    if (!videoEl) return;
    if (videoEl.paused) {
      void videoEl.play();
    } else {
      videoEl.pause();
    }
  }

  function time(seconds: number) {
    const total = Math.floor(seconds);
    const minutes = Math.floor(total / 60);
    return `${minutes}:${String(total % 60).padStart(2, "0")}`;
  }
</script>

<div class="frame-view">
  <div class="canvas-area" bind:clientWidth={wrapW} bind:clientHeight={wrapH}>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="canvas"
      class:dragging={dragging !== null}
      role="application"
      aria-label="Lienzo de encuadre"
      tabindex="0"
      onkeydown={keyDown}
      style:width={`${display.width}px`}
      style:height={`${display.height}px`}
      onpointerdown={pointerDown}
      onpointermove={pointerMove}
      onpointerup={pointerUp}
      onpointercancel={pointerUp}
    >
      {#if info}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video
          bind:this={videoEl}
          src={videoUrl(project.videoPath)}
          preload="auto"
          playsinline
          style={videoStyle}
          onloadedmetadata={() => {
            if (videoEl && videoEl.duration > 0) {
              videoEl.currentTime = Math.min(0.1, videoEl.duration / 2);
            }
          }}
          onplay={() => (playing = true)}
          onpause={() => (playing = false)}
          ontimeupdate={() => (currentTime = videoEl?.currentTime ?? 0)}
        ></video>
        <div class="thirds"></div>
      {:else}
        <p class="missing">No se encuentra el vídeo de este proyecto.</p>
      {/if}
    </div>
  </div>

  <aside class="inspector">
    <section>
      <h2>Formato</h2>
      <div class="format-grid">
        {#each FORMATS as item}
          <button
            class="format"
            class:active={frame.format === item.id}
            onclick={() => setFormat(item.id)}
          >
            <span
              class="shape"
              style:aspect-ratio={`${item.aspect}`}
            ></span>
            <span>{item.title}</span>
          </button>
        {/each}
      </div>
    </section>

    <section>
      <h2>Encuadre</h2>
      <label class="slider">
        <span>Zoom</span>
        <strong>{frame.zoom.toFixed(2)}×</strong>
        <input
          type="range"
          min="1"
          max="4"
          step="0.01"
          value={frame.zoom}
          oninput={(event) => setZoom(Number(event.currentTarget.value))}
        />
      </label>
      <div class="row">
        <button onclick={center}>Centrar</button>
        <button onclick={togglePlay}>{playing ? "Pausar" : "Reproducir"}</button>
      </div>
      <p class="time">{time(currentTime)} / {time(info?.duration ?? 0)}</p>
    </section>

    <section class="meta">
      <h2>Vídeo</h2>
      {#if info}
        <dl>
          <div><dt>Resolución</dt><dd>{info.width} × {info.height}</dd></div>
          <div><dt>Duración</dt><dd>{time(info.duration)}</dd></div>
          <div><dt>FPS</dt><dd>{info.fps.toFixed(2)}</dd></div>
          <div><dt>Códec</dt><dd>{info.codec || "—"}</dd></div>
          <div><dt>Audio</dt><dd>{info.hasAudio ? "Sí" : "No"}</dd></div>
        </dl>
      {:else}
        <p class="hint">Sin metadatos: el vídeo no está disponible.</p>
      {/if}
      <p class="path" title={project.folder}>{project.folder}</p>
    </section>
  </aside>
</div>