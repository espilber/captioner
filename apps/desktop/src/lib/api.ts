import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { ProjectDocument, ProjectView, RecentProject, VideoInfo } from "./types";

export async function pickVideo(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    title: "Elegir vídeo",
    filters: [
      {
        name: "Vídeo",
        extensions: ["mp4", "mov", "m4v", "mkv", "webm"],
      },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export function probeVideo(path: string): Promise<VideoInfo> {
  return invoke("probe_video", { path });
}

export function createProject(videoPath: string): Promise<ProjectView> {
  return invoke("create_project", { videoPath });
}

export function openProject(folder: string): Promise<ProjectView> {
  return invoke("open_project", { folder });
}

export function saveProject(folder: string, document: ProjectDocument): Promise<ProjectDocument> {
  return invoke("save_project", { folder, document });
}

export function listRecent(): Promise<RecentProject[]> {
  return invoke("list_recent");
}

export function removeRecent(folder: string): Promise<void> {
  return invoke("remove_recent", { folder });
}

export function videoUrl(path: string): string {
  return convertFileSrc(path);
}

export function fontPath(font: string): Promise<string> {
  return invoke("font_path", { font });
}

export function exportProject(
  folder: string,
  document: ProjectDocument,
): Promise<ExportResult> {
  return invoke("export_project", { folder, document });
}

export function cancelExport(): Promise<boolean> {
  return invoke("cancel_export");
}

export function revealExport(path: string): Promise<void> {
  return invoke("reveal_export", { path });
}

export function modelStatus(): Promise<ModelStatus> {
  return invoke("model_status");
}

export function downloadModel(): Promise<ModelStatus> {
  return invoke("download_model");
}

export function transcribeProject(
  folder: string,
  language: string | null,
): Promise<TranscriptionResult> {
  return invoke("transcribe_project", { folder, language });
}

export function cancelTranscription(): Promise<boolean> {
  return invoke("cancel_transcription");
}