export type Action = { id: string; label: string };

const IMAGE = ["png", "jpg", "jpeg", "webp", "bmp", "gif", "tif", "tiff"];
const VIDEO = ["mp4", "mov", "mkv", "webm", "avi"];
const AUDIO = ["wav", "flac", "m4a", "ogg", "opus", "aac"];

const LABEL: Record<string, string> = {
  shrink: "Уменьшить",
  png: "В PNG",
  jpg: "В JPG",
  webp: "В WEBP",
  mp4: "В MP4",
  gif: "В GIF",
  mp3: "В MP3",
  move: "Переместить",
};

export const act: { path: string | null; busy: boolean; error: string | null } = { path: null, busy: false, error: null };

export function actionsFor(name: string, dir: boolean): Action[] {
  const dot = name.lastIndexOf(".");
  let ext = dir || dot < 0 ? "" : name.slice(dot + 1).toLowerCase();
  if (ext === "jpeg") ext = "jpg";
  let ids: string[] = [];
  if (IMAGE.includes(ext)) ids = ["shrink", "png", "jpg", "webp"];
  else if (VIDEO.includes(ext)) ids = ["mp4", "gif", "mp3"];
  else if (AUDIO.includes(ext)) ids = ["mp3"];
  return [...ids.filter((id) => id !== ext), "move"].map((id) => ({ id, label: LABEL[id] }));
}
