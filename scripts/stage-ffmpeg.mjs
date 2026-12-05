#!/usr/bin/env node
import { chmodSync, cpSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const destination = path.join(root, "apps/desktop/src-tauri/bin");
mkdirSync(destination, { recursive: true });
for (const name of readdirSync(destination)) {
  if (name !== ".gitkeep") rmSync(path.join(destination, name), { recursive: true, force: true });
}

if (process.platform === "darwin") {
  for (const name of ["ffmpeg", "ffprobe"]) {
    const source = path.join(root, "vendor/ffmpeg/macos", name);
    if (!existsSync(source)) throw new Error(`Falta el binario ${source}`);
    const target = path.join(destination, name);
    cpSync(source, target);
    chmodSync(target, 0o755);
  }
  console.log("FFmpeg y ffprobe de macOS preparados en src-tauri/bin");
} else {
  console.log(
    `FFmpeg empaquetado pendiente en ${process.platform}/${process.arch}: se usará el del sistema`,
  );
}