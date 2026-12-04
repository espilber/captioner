import type { VideoFormat } from "./types";
import { pixelSize } from "./types";

export type Size = { width: number; height: number };
export type Point = { x: number; y: number };
export type Rect = { x: number; y: number; width: number; height: number };

export type CropGeometry = {
  sourceSize: Size;
  canvasSize: Size;
  zoom: number;
  center: Point;
  scale: number;
  cropSize: Size;
  cropRect: Rect;
  displaySize: Size;
  videoOffset: Size;
};

export const MIN_ZOOM = 1;
export const MAX_ZOOM = 4;

export function cropGeometry(
  sourceSize: Size,
  canvasSize: Size,
  zoom: number,
  center: Point,
): CropGeometry {
  const source = {
    width: Math.max(sourceSize.width, 1),
    height: Math.max(sourceSize.height, 1),
  };
  const canvas = {
    width: Math.max(canvasSize.width, 1),
    height: Math.max(canvasSize.height, 1),
  };
  const clampedZoom = Math.min(Math.max(zoom, MIN_ZOOM), MAX_ZOOM);
  const fillScale = Math.max(canvas.width / source.width, canvas.height / source.height);
  const scale = fillScale * clampedZoom;
  const cropWidth = Math.min(source.width, canvas.width / scale);
  const cropHeight = Math.min(source.height, canvas.height / scale);
  const halfX = cropWidth / source.width / 2;
  const halfY = cropHeight / source.height / 2;
  const clampedCenter = {
    x: Math.min(Math.max(center.x, halfX), 1 - halfX),
    y: Math.min(Math.max(center.y, halfY), 1 - halfY),
  };
  const x = clampedCenter.x * source.width - cropWidth / 2;
  const y = clampedCenter.y * source.height - cropHeight / 2;
  const cropRect = {
    x: Math.min(Math.max(x, 0), source.width - cropWidth),
    y: Math.min(Math.max(y, 0), source.height - cropHeight),
    width: cropWidth,
    height: cropHeight,
  };
  return {
    sourceSize: source,
    canvasSize: canvas,
    zoom: clampedZoom,
    center: clampedCenter,
    scale,
    cropSize: { width: cropWidth, height: cropHeight },
    cropRect,
    displaySize: {
      width: source.width * scale,
      height: source.height * scale,
    },
    videoOffset: {
      width: (source.width / 2 - (cropRect.x + cropRect.width / 2)) * scale,
      height: (source.height / 2 - (cropRect.y + cropRect.height / 2)) * scale,
    },
  };
}

/** Centro resultante de arrastrar el vídeo `dx`/`dy` puntos de lienzo. */
export function dragCenter(
  geometry: CropGeometry,
  center: Point,
  delta: Point,
): Point {
  const midX = geometry.cropRect.x + geometry.cropRect.width / 2;
  const midY = geometry.cropRect.y + geometry.cropRect.height / 2;
  const rawX = (midX - delta.x / geometry.scale) / geometry.sourceSize.width;
  const rawY = (midY - delta.y / geometry.scale) / geometry.sourceSize.height;
  const halfX = geometry.cropSize.width / geometry.sourceSize.width / 2;
  const halfY = geometry.cropSize.height / geometry.sourceSize.height / 2;
  return {
    x: Math.min(Math.max(rawX, halfX), 1 - halfX),
    y: Math.min(Math.max(rawY, halfY), 1 - halfY),
  };
}

export function canvasSize(format: VideoFormat): Size {
  return pixelSize(format, 1080);
}