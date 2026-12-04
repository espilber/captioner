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