export type Kind = "dev" | "database" | "other" | "system";

export interface PortInfo {
  port: number;
  pid: number;
  name: string;
  label: string;
  kind: Kind;
  canOpen: boolean;
  canStop: boolean;
  canRestart: boolean;
  error: "exited" | "no-port" | "start-failed" | null;
  output: string | null;
}

export interface Settings {
  language: "tr" | "en";
  theme: string;
  startAtLogin: boolean;
  autoUpdateCheck: boolean;
  lastUpdateCheck: number;
}

export interface AppInfo {
  version: string;
  platform: string;
  configPath: string;
}
