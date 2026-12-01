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
}

export type CardId = "sessions" | "limits" | "music" | "github" | "weather";

export interface Peek {
  card: CardId;
  seconds: number;
}
