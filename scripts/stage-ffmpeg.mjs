#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const destination = path.join(root, "apps/desktop/src-tauri/bin");
mkdirSync(destination, { recursive: true });
for (const name of readdirSync(destination)) {
  if (name !== ".gitkeep") rmSync(path.join(destination, name), { recursive: true, force: true });
}

const caches = {
  "win32-x64": {
    asset: "ffmpeg-n9.1-latest-win64-lgpl-9.1.zip",
    exe: true,
  },
  "win32-arm64": {
    asset: "ffmpeg-n9.1-latest-winarm64-lgpl-9.1.zip",
    exe: true,
  },
  "linux-x64": {
    asset: "ffmpeg-n9.1-latest-linux64-lgpl-9.1.tar.xz",
    exe: false,
  },
};

function copyMac() {
  for (const name of ["ffmpeg", "ffprobe"]) {
    const source = path.join(root, "vendor/ffmpeg/macos", name);
    if (!existsSync(source)) throw new Error(`Falta el binario ${source}`);
    const target = path.join(destination, name);
    cpSync(source, target);
    chmodSync(target, 0o755);
  }
  console.log("FFmpeg y ffprobe de macOS preparados en src-tauri/bin");
}

function findFile(directory, name) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      const found = findFile(full, name);
      if (found) return found;
    } else if (entry.name.toLowerCase() === name.toLowerCase()) {
      return full;
    }
  }
  return null;
}

function copyWindowsOrLinux(key) {
  const entry = caches[key];
  const asset = entry.asset;
  const cache = path.join(root, "vendor/ffmpeg/cache");
  const download = path.join(cache, asset);
  mkdirSync(cache, { recursive: true });
  if (!existsSync(download)) {
    const url = `https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/${asset}`;
    console.log(`Descargando ${asset}…`);
    execFileSync("curl", ["-L", "--fail", "--retry", "3", "-o", download, url], {
      stdio: "inherit",
    });
  }
  const extracted = path.join(cache, `${asset}.d`);
  rmSync(extracted, { recursive: true, force: true });
  mkdirSync(extracted, { recursive: true });
  execFileSync("tar", ["-xf", download, "-C", extracted], { stdio: "inherit" });

  const names = entry.exe ? ["ffmpeg.exe", "ffprobe.exe"] : ["ffmpeg", "ffprobe"];
  for (const name of names) {
    const source = findFile(extracted, name);
    if (!source) throw new Error(`No se encontró ${name} en ${asset}`);
    const target = path.join(destination, name);
    cpSync(source, target);
    if (!entry.exe) chmodSync(target, 0o755);
    const megabytes = (statSync(target).size / 1048576).toFixed(0);
    console.log(`${name}: ${megabytes} MB`);
  }
  const license = findFile(extracted, "LICENSE.txt");
  if (license) cpSync(license, path.join(destination, "LICENSE-BTBN.txt"));
  console.log(`FFmpeg estático de ${key} preparado en src-tauri/bin`);
}

const platform = process.env.STAGE_PLATFORM ?? process.platform;
const arch = process.env.STAGE_ARCH ?? process.arch;
const key = `${platform}-${arch}`;
if (platform === "darwin") {
  copyMac();
} else if (caches[key]) {
  copyWindowsOrLinux(key);
} else {
  console.log(`Sin binarios empaquetados para ${key}: se usará el FFmpeg del sistema`);
}