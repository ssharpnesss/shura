export interface Polled<T> {
  value: T | null;
  error: string | null;
}

export interface Weather {
  temp: number;
  code: number;
  min: number;
  max: number;
  hourly: { time: string; temp: number; code: number }[];
}

export interface Calendar {
  total: number;
  weeks: number[][];
  current_streak: number;
  longest_streak: number;
  login: string;
  avatar_url: string;
}

export interface Media {
  title: string;
  artist: string;
  playing: boolean;
  art: string | null;
  position: number;
  duration: number;
  updated: number;
  app: string;
}

export interface LimitWindow {
  used_percentage: number;
  resets_at: number;
}

export interface Limits {
  five_hour: LimitWindow | null;
  seven_day: LimitWindow | null;
}

export type SessionStatus = "Working" | "WaitingUser" | "WaitingPermission";

export type ActKind = "Thinking" | "Reading" | "Editing" | "Running" | "Other";

export interface Session {
  id: string;
  cwd: string;
  status: SessionStatus;
  started: number;
  last_event: number;
  kind: ActKind;
  action: string;
  last: { text: string; meta: string | null } | null;
}

export interface State {
  weather: Polled<Weather>;
  github: Polled<Calendar>;
  media: Media;
  limits: Limits | null;
  limits_error: string | null;
  sessions: Session[];
  threshold: number;
  audio: Audio;
  sys: Sys;
  net: Net;
  clips: string[];
  shelf: ShelfItem[];
  notes: Note[];
  left: CardId[];
  right: CardId[];
}

export interface Audio {
  volume: number;
  muted: boolean;
  output: string;
  outputs: { id: string; name: string }[];
  mic: boolean;
  mic_muted: boolean;
  mic_users: string[];
}

export interface Sys {
  cpu: number;
  ram_used: number;
  ram_total: number;
  gpu: { name: string; load: number; temp: number; vram_used: number; vram_total: number } | null;
  battery: { percent: number; charging: boolean } | null;
}

export interface Net {
  vpn: string | null;
  proxy: string | null;
  down: number;
  up: number;
  online: boolean;
}

export interface ShelfItem {
  path: string;
  name: string;
  dir: boolean;
}

export interface Note {
  id: number;
  app: string;
  title: string;
  body: string;
  time: number;
}

export type CardId =
  | "sessions"
  | "limits"
  | "music"
  | "github"
  | "weather"
  | "volume"
  | "mic"
  | "shelf"
  | "clipboard"
  | "timer"
  | "system"
  | "network"
  | "notify";

export interface Peek {
  card: CardId;
  seconds: number;
}
