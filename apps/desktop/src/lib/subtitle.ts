import type { Word } from "./types";

/** Tiempo editable con centésimas: `0:02.10` o `1:02:03.45`. */
export function timecode(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00.00";
  const hundredths = Math.round(seconds * 100);
  const total = Math.floor(hundredths / 100);
  const fraction = hundredths % 100;
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const rest = total % 60;
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${String(rest).padStart(2, "0")}.${String(fraction).padStart(2, "0")}`;
  }
  return `${minutes}:${String(rest).padStart(2, "0")}.${String(fraction).padStart(2, "0")}`;
}

export function parseTimecode(text: string): number | null {
  const normalized = text.trim().replace(",", ".");
  if (!normalized) return null;
  const parts = normalized.split(":");
  if (parts.length < 1 || parts.length > 3) return null;
  let seconds = 0;
  for (const part of parts) {
    const value = Number(part);
    if (!Number.isFinite(value) || value < 0) return null;
    seconds = seconds * 60 + value;
  }
  return Number.isFinite(seconds) ? seconds : null;
}

function graphemes(text: string): number {
  return [...text].length;
}

function normalize(text: string): string {
  return text.split(/\s+/).filter(Boolean).join(" ");
}

export function isPunctuation(word: string): boolean {
  return ".,;:!?%)]}»”’…".includes(word[0] ?? "");
}

export function joinWords(words: string[]): string {
  let result = "";
  for (const raw of words) {
    const word = raw.trim();
    if (!word) continue;
    if (result && !isPunctuation(word)) result += " ";
    result += word;
  }
  return result;
}

/** Reparte la duración del tramo entre las palabras por longitud. */
export function redistributeWords(text: string, start: number, end: number): Word[] {
  const words = normalize(text).split(" ").filter(Boolean);
  if (words.length === 0) return [];
  const total = Math.max(0.1, end - start);
  const weights = words.map((word) => Math.max(graphemes(word), 1));
  const sum = weights.reduce((left, right) => left + right, 0);
  let cursor = Math.max(0, start);
  const result: Word[] = [];
  words.forEach((word, index) => {
    const span = (total * weights[index]) / sum;
    const finish = Math.min(Math.max(0, end), cursor + span);
    result.push({ text: word, start: cursor, end: finish });
    cursor = finish;
  });
  const last = result[result.length - 1];
  if (last) last.end = Math.max(last.start + 0.01, Math.max(0, end));
  return result;
}

/** Lleva los tiempos de un rango al otro conservando la posición relativa. */
export function retimeWords(
  words: Word[],
  fromStart: number,
  fromEnd: number,
  toStart: number,
  toEnd: number,
): Word[] {
  if (toEnd <= toStart || words.length === 0) return [];
  const oldDuration = fromEnd - fromStart;
  if (oldDuration <= 0) return [];
  const scale = (toEnd - toStart) / oldDuration;
  return words.map((word) => {
    const mappedStart = toStart + (word.start - fromStart) * scale;
    const mappedEnd = toStart + (word.end - fromStart) * scale;
    const start = Math.min(Math.max(toStart, mappedStart), toEnd);
    const end = Math.max(start, Math.min(toEnd, mappedEnd));
    return { text: word.text, start, end };
  });
}

export function wordsMatch(words: Word[], text: string): boolean {
  return normalize(joinWords(words.map((word) => word.text))) === normalize(text);
}