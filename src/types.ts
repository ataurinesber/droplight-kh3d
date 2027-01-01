export type Lang = 'fr' | 'en';
export type Tab = 'play' | 'clean' | 'settings' | 'mods' | 'backups' | 'steam';

export interface SteamInfo {
  root: string | null;
  game_dir: string | null;
  kind: string;
  config: string | null;
  save_dir: string | null;
  appid_file: boolean;
  bypass_file: boolean;
  intro_skipped: boolean;
}

export interface TargetInfo {
  id: string;
  label: string;
  bytes: number;
}

export interface Status {
  steam: SteamInfo;
  targets: TargetInfo[];
  protected: string[];
  free_bytes: number;
  platform: string;
}

export interface Config28 {
  width: number;
  height: number;
  display_mode: number;
  volumes: [number, number, number, number];
}

export interface Settings {
  language: string;
  fps60: boolean;
  dinput8: boolean;
  mangohud: boolean;
  gamemode: boolean;
  custom_game_dir: string | null;
}

export interface BackupEntry {
  path: string;
  name: string;
  bytes: number;
  is_dir: boolean;
}

export interface ModEntry {
  name: string;
  disabled: boolean;
}
