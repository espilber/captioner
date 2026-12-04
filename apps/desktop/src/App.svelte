<script lang="ts">
  import { onMount } from "svelte";
  import {
    createProject,
    listRecent,
    openProject,
    pickVideo,
    removeRecent,
    saveProject,
  } from "./lib/api";
  import type { ProjectView, RecentProject } from "./lib/types";
  import ExportView from "./lib/ExportView.svelte";
  import FrameView from "./lib/FrameView.svelte";
  import ImportView from "./lib/ImportView.svelte";
  import SubtitlesView from "./lib/SubtitlesView.svelte";

  let project = $state<ProjectView | null>(null);
  let recent = $state<RecentProject[]>([]);
  let step = $state<"import" | "frame" | "subtitles" | "export">("import");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let saveStatus = $state("Sin cambios");
  let saveTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    void refreshRecent();
  });

  async function refreshRecent() {
    try {
      recent = await listRecent();
    } catch (cause) {
      error = String(cause);
    }
  }

  async function importVideo() {
    error = null;
    const path = await pickVideo();
    if (!path) return;
    busy = true;
    try {
      project = await createProject(path);
      step = "frame";
      saveStatus = "Guardado";
      await refreshRecent();
    } catch (cause) {
      error = String(cause);
    } finally {
      busy = false;
    }
  }

  async function open(folder: string) {
    error = null;
    busy = true;
    try {
      project = await openProject(folder);
      step = "frame";
      saveStatus = "Guardado";
      await refreshRecent();
    } catch (cause) {
      error = String(cause);
    } finally {
      busy = false;
    }
  }

  async function forget(folder: string, event: MouseEvent) {
    event.stopPropagation();
    try {
      await removeRecent(folder);
      await refreshRecent();
    } catch (cause) {
      error = String(cause);
    }
  }

  function scheduleSave() {
    if (!project) return;
    saveStatus = "Guardando…";
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      if (!project) return;
      try {
        project.document = await saveProject(project.folder, project.document);
        saveStatus = "Guardado";
      } catch (cause) {
        saveStatus = "Error al guardar";
        error = String(cause);
      }
    }, 450);
  }

  async function saveNow() {
    if (!project) return;
    project.document = await saveProject(project.folder, project.document);
    saveStatus = "Guardado";
  }

  function closeProject() {
    project = null;
    step = "import";
    error = null;
    saveStatus = "Sin cambios";
  }
</script>

<div class="app">
  <aside class="sidebar">
    <div class="brand">
      <span class="mark" aria-hidden="true"></span>
      <div>
        <strong>Captioner</strong>
        <small>multiplataforma</small>
      </div>
    </div>

    <button class="new" onclick={importVideo} disabled={busy}>
      <span>+</span> Nuevo proyecto
    </button>

    <div class="projects">
      <div class="projects-head">
        <span>Proyectos</span>
        <span>{recent.length}/10</span>
      </div>
      {#if recent.length === 0}
        <p class="empty">Todavía no hay proyectos.</p>
      {:else}
        {#each recent as item (item.folder)}
          <button
            class="project"
            class:active={project?.folder === item.folder}
            onclick={() => open(item.folder)}
          >
            <span class="project-name">{item.name}</span>
            <span class="project-path">{item.folder}</span>
            <span
              class="forget"
              role="button"
              tabindex="0"
              title="Quitar de la lista"
              onclick={(event) => forget(item.folder, event)}
              onkeydown={(event) => {
                if (event.key === "Enter") forget(item.folder, event);
              }}>×</span
            >
          </button>
        {/each}
      {/if}
    </div>

    {#if project}
      <button class="close" onclick={closeProject}>Cerrar proyecto</button>
    {/if}
  </aside>

  <main class="workspace">
    <header class="topbar">
      <nav class="tabs">
        <button class:active={step === "import"} onclick={() => (step = "import")}>
          Importar
        </button>
        <button
          class:active={step === "frame"}
          disabled={!project}
          onclick={() => (step = "frame")}
        >
          Encuadrar
        </button>
        <button
          class:active={step === "subtitles"}
          disabled={!project}
          onclick={() => (step = "subtitles")}
        >
          Subtítulos
        </button>
        <button
          class:active={step === "export"}
          disabled={!project}
          onclick={() => (step = "export")}
        >
          Exportar
        </button>
      </nav>
      <div class="status">
        {#if project}
          <span class="project-title">{project.document.name}</span>
          <span class="save" class:error={saveStatus.startsWith("Error")}>{saveStatus}</span>
        {/if}
      </div>
    </header>

    <section class="content">
      {#if step === "import" || !project}
        {#if project}
          <div class="import-view">
            <div class="import-card">
              <h1>{project.document.name}</h1>
              <p>{project.folder}</p>
              <div class="row">
                <button class="primary" onclick={() => (step = "frame")}>
                  Ir a Encuadrar
                </button>
                <button onclick={importVideo}>Nuevo proyecto…</button>
              </div>
              {#if error}<p class="error">{error}</p>{/if}
            </div>
          </div>
        {:else}
          <ImportView {busy} {error} onpick={importVideo} />
        {/if}
      {:else if step === "frame" && project}
        <FrameView {project} onchange={scheduleSave} />
      {:else if step === "subtitles" && project}
        {#key project.folder}
          <SubtitlesView {project} onchange={scheduleSave} />
        {/key}
      {:else if step === "export" && project}
        {#key project.folder}
          <ExportView {project} onchange={scheduleSave} onsave={saveNow} />
        {/key}
      {/if}
    </section>

    {#if error && project && (step === "frame" || step === "subtitles" || step === "export")}
      <div class="toast" role="alert">{error}</div>
    {/if}
  </main>
</div>