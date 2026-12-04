export type VideoFormat = "3:4" | "4:5" | "9:16" | "1:1" | "4:3" | "16:9";
export type ExportQuality = "high" | "low";

export type Word = {
  text: string;
  start: number;
  end: number;
};

export type Cue = {
  id: string;
  start: number;
  end: number;
  text: string;
  words: Word[];
};

export type Frame = {
  format: VideoFormat;
  zoom: number;
  centerX: number;
  centerY: number;
};

export type ProjectDocument = {
  schema: string;
  schemaVersion: number;
  name: string;
  createdAt: string;
  updatedAt: string;
  video: { fileName: string } | null;
  frame: Frame;
  subtitles: {
    included: boolean;
    font: string;
    size: number;
    marginPercent: number;
    cues: Cue[];
  };
  export: {
    width: number;
    quality: ExportQuality;
    poster: boolean;
  };
  lastStep: string | null;
  importedFrom: unknown | null;
};

export type VideoInfo = {
  width: number;
  height: number;
  duration: number;
  fps: number;
  hasAudio: boolean;
  codec: string;
};

export type ProjectView = {
  folder: string;
  document: ProjectDocument;
  videoPath: string;
  info: VideoInfo | null;
};

export type RecentProject = {
  folder: string;
  name: string;
  openedAt: string;
};

export const FORMATS: { id: VideoFormat; title: string; aspect: number }[] = [
  { id: "3:4", title: "3:4", aspect: 3 / 4 },
  { id: "4:5", title: "4:5", aspect: 4 / 5 },
  { id: "9:16", title: "9:16", aspect: 9 / 16 },
  { id: "1:1", title: "1:1", aspect: 1 },
  { id: "4:3", title: "4:3", aspect: 4 / 3 },
  { id: "16:9", title: "16:9", aspect: 16 / 9 },
];

/** Tamaño de salida para un ancho dado, redondeado a par. */
export function pixelSize(format: VideoFormat, width = 1080): { width: number; height: number } {
  const item = FORMATS.find((entry) => entry.id === format) ?? FORMATS[0];
  if (width === 640 && format === "3:4") return { width: 640, height: 854 };
  const value = Math.round(width / item.aspect);
  return { width: width - (width % 2), height: Math.max(2, value - (value % 2)) };
}

export type ExportProgress = {
  stage: "video" | "poster" | "done";
  percent: number;
  seconds: number;
  speed: string | null;
};

export type ExportResult = {
  videoPath: string;
  posterPath: string | null;
  warning: string | null;
};

export const PRESETS: {
  id: string;
  title: string;
  format: VideoFormat;
  width: number;
  quality: ExportQuality;
}[] = [
  { id: "reel", title: "Reel / TikTok / Shorts", format: "9:16", width: 1080, quality: "high" },
  { id: "feed", title: "Instagram Feed", format: "4:5", width: 1080, quality: "high" },
  { id: "square", title: "Instagram cuadrado", format: "1:1", width: 1080, quality: "high" },
  { id: "youtube", title: "YouTube", format: "16:9", width: 1080, quality: "high" },
  { id: "youtube43", title: "YouTube 4:3", format: "4:3", width: 1080, quality: "high" },
  { id: "linkedin", title: "LinkedIn", format: "4:5", width: 1080, quality: "high" },
  { id: "whatsapp", title: "WhatsApp / correo", format: "3:4", width: 640, quality: "high" },
];

export function matchPreset(
  format: VideoFormat,
  width: number,
  quality: ExportQuality,
): string {
  return (
    PRESETS.find(
      (preset) =>
        preset.format === format && preset.width === width && preset.quality === quality,
    )?.id ?? "custom"
  );
}

export type CaptionerFont =
  | "carter-one"
  | "anton"
  | "bebas-neue"
  | "barlow-condensed"
  | "montserrat"
  | "lora";

export const FONTS: { id: CaptionerFont; title: string }[] = [
  { id: "carter-one", title: "Carter One" },
  { id: "anton", title: "Anton" },
  { id: "bebas-neue", title: "Bebas Neue" },
  { id: "barlow-condensed", title: "Barlow Condensed Semibold" },
  { id: "montserrat", title: "Montserrat Bold" },
  { id: "lora", title: "Lora Bold" },
];

export type ModelStatus = {
  path: string;
  exists: boolean;
  size: number;
  managed: boolean;
};

export type ModelProgress = {
  received: number;
  total: number;
  percent: number;
};

export type TranscribeProgress = {
  percent: number;
  stage: "loading" | "transcribing" | "done" | "cancelled";
};

export type TranscriptionResult = {
  document: ProjectDocument;
  cues: number;
  words: number;
};