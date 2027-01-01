export type Lang = 'fr' | 'en';
export type Tab = 'play' | 'recomp' | 'clean' | 'settings' | 'mods' | 'backups' | 'steam';

export interface SteamInfo {
  root: string | null;
  game_dir: string | null;
  installing: boolean;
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
  rom_path?: string | null;
  recomp_bin?: string | null;
  zakuro_bin?: string | null;
}

export interface RomInfo {
  path: string;
  format: string;
  title_id: string;
  product_code: string;
  maker_code: string;
  decrypted: boolean;
  size_bytes: number;
  compiled_lib: string | null;
}

export interface RecompTools {
  recomp_bin: string | null;
  zakuro_bin: string | null;
  c_compiler: string | null;
  lib_dir: string;
  settings_path: string;
}

export interface ZakuroConfig {
  language: string;
  resolution: number;
  scale: number;
  layout: string;
  top_shape: string;
  filter: string;
  frame_interpolation: boolean;
  texture_packs: boolean;
  show_fps: boolean;
  no_touch_controls: boolean;
  volume: number;
}

export interface BackupEntry {
  path: string;
  name: string;
  bytes: number;
  is_dir: boolean;
}

export interface SaveFileEntry {
  name: string;
  bytes: number;
}

export interface SaveOverview {
  kind: 'steam' | 'recomp';
  title_id: string | null;
  save_dir: string | null;
  backup_dir: string | null;
  default_export_dir: string;
  files: SaveFileEntry[];
  total_bytes: number;
  backups: BackupEntry[];
}

export interface TransferResult {
  path: string;
  files: number;
  backup_path: string | null;
}

export interface ModEntry {
  name: string;
  disabled: boolean;
}
