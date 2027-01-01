import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { COMMUNITY_MODS, t } from './i18n';
import type {
  Config28,
  Lang,
  ModEntry,
  RecompTools,
  RomInfo,
  SaveOverview,
  Settings,
  Status,
  Tab,
  TransferResult,
  ZakuroConfig,
} from './types';

function formatBytes(bytes: number): string {
  if (bytes <= 0) return '0 o';
  const units = ['o', 'Ko', 'Mo', 'Go', 'To'];
  let val = bytes;
  let i = 0;
  while (val >= 1024 && i < units.length - 1) {
    val /= 1024;
    i += 1;
  }
  return `${val.toFixed(i >= 3 ? 2 : i === 0 ? 0 : 1)} ${units[i]}`;
}

function Logo() {
  return (
    <svg width="34" height="34" viewBox="0 0 36 36" fill="none" aria-hidden="true">
      <rect x="1" y="1" width="34" height="34" rx="10" fill="#141110" stroke="#fde68a" strokeOpacity="0.5" />
      <path d="M22.5 9.5A9 9 0 1 0 26.5 22a7 7 0 1 1-4-12.5Z" fill="#fde68a" />
      <circle cx="22.5" cy="13.5" r="2.2" fill="#5eead4" />
    </svg>
  );
}

function NavIcon({ id }: { id: Tab }) {
  const props = {
    width: 16,
    height: 16,
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.9,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
  };
  switch (id) {
    case 'play':
      return (
        <svg {...props}>
          <polygon points="6 4 20 12 6 20 6 4" />
        </svg>
      );
    case 'recomp':
      return (
        <svg {...props}>
          <rect x="4" y="4" width="16" height="16" rx="2" />
          <path d="M9 9h6v6H9z" />
          <path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 14h3M1 9h3M1 14h3" />
        </svg>
      );
    case 'clean':
      return (
        <svg {...props}>
          <path d="M3 6h18" />
          <path d="M8 6V4h8v2" />
          <path d="M19 6l-1 14H6L5 6" />
        </svg>
      );
    case 'settings':
      return (
        <svg {...props}>
          <line x1="4" y1="7" x2="20" y2="7" />
          <circle cx="9" cy="7" r="2.5" fill="var(--canvas)" />
          <line x1="4" y1="17" x2="20" y2="17" />
          <circle cx="15" cy="17" r="2.5" fill="var(--canvas)" />
        </svg>
      );
    case 'mods':
      return (
        <svg {...props}>
          <path d="M12 3l2.2 5.8L20 11l-5.8 2.2L12 19l-2.2-5.8L4 11l5.8-2.2L12 3Z" />
        </svg>
      );
    case 'backups':
      return (
        <svg {...props}>
          <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
          <path d="M3 3v5h5" />
          <path d="M12 7v5l3 2" />
        </svg>
      );
    case 'steam':
      return (
        <svg {...props}>
          <circle cx="12" cy="12" r="9" />
          <path d="M3.6 9h16.8" />
          <path d="M12 3a13 13 0 0 1 0 18" />
        </svg>
      );
  }
}

const RES_PRESETS: [number, number][] = [
  [1280, 720],
  [1280, 800],
  [1600, 900],
  [1920, 1080],
  [2560, 1440],
];

const DEFAULT_SETTINGS: Settings = {
  language: 'auto',
  fps60: false,
  dinput8: false,
  mangohud: false,
  gamemode: false,
  custom_game_dir: null,
};

function detectSystemLang(): Lang {
  if (typeof navigator === 'undefined') return 'en';
  const raw = (navigator.languages?.[0] ?? navigator.language ?? 'en').toLowerCase();
  return raw.startsWith('fr') ? 'fr' : 'en';
}

export function App() {
  const [tab, setTab] = useState<Tab>('play');
  const [status, setStatus] = useState<Status | null>(null);
  const [artwork, setArtwork] = useState<string | null>(null);
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [config, setConfig] = useState<Config28 | null>(null);
  const [selectedTargets, setSelectedTargets] = useState<string[]>([]);
  const [confirmClean, setConfirmClean] = useState(false);
  const [saveTab, setSaveTab] = useState<'steam' | 'recomp'>('recomp');
  const [steamSaves, setSteamSaves] = useState<SaveOverview | null>(null);
  const [recompSaves, setRecompSaves] = useState<SaveOverview | null>(null);
  const [saveTitleId, setSaveTitleId] = useState('0004000000095500');
  const saveTitleIdRef = useRef('0004000000095500');
  const tidEditedRef = useRef(false);
  const [exportDir, setExportDir] = useState('');
  const [importSaveDir, setImportSaveDir] = useState('');
  const [mods, setMods] = useState<ModEntry[]>([]);
  const [launchOpt, setLaunchOpt] = useState('');
  const [manualDir, setManualDir] = useState('');
  const [importPath, setImportPath] = useState('');
  const [romPath, setRomPath] = useState('');
  const [recompBinInput, setRecompBinInput] = useState('');
  const [zakuroBinInput, setZakuroBinInput] = useState('');
  const [romInfo, setRomInfo] = useState<RomInfo | null>(null);
  const [recompTools, setRecompTools] = useState<RecompTools | null>(null);
  const [recompCfg, setRecompCfg] = useState<ZakuroConfig | null>(null);
  const [recompLog, setRecompLog] = useState('');
  const [recompProgress, setRecompProgress] = useState<string | null>(null);
  const [toast, setToast] = useState<{ msg: string; kind: 'ok' | 'err' } | null>(null);
  const [busy, setBusy] = useState(false);

  const lang: Lang =
    settings.language === 'fr' || settings.language === 'en' ? settings.language : detectSystemLang();
  const tr = t(lang);
  const gameDir = status?.steam.game_dir ?? null;
  const installing = Boolean(status?.steam.installing);
  const recompReady = Boolean(romInfo?.compiled_lib && recompTools?.zakuro_bin);
  const removableTargets = (status?.targets ?? []).filter((x) => x.bytes > 0);
  const reclaimable = removableTargets.reduce((a, b) => a + b.bytes, 0);

  const notify = (msg: string, kind: 'ok' | 'err' = 'ok') => setToast({ msg, kind });

  const refreshAll = useCallback(async () => {
    try {
      const s = await invoke<Settings>('get_settings');
      setSettings(s);
      setRecompBinInput(s.recomp_bin ?? '');
      setZakuroBinInput(s.zakuro_bin ?? '');
      const [st, art, opt, rTools, rCfg, stSaves] = await Promise.all([
        invoke<Status>('get_status', { path: s.custom_game_dir ?? null }),
        invoke<string | null>('get_artwork', { path: s.custom_game_dir ?? null }),
        invoke<string>('steam_option', { path: s.custom_game_dir ?? null }),
        invoke<RecompTools>('recomp_tools'),
        invoke<ZakuroConfig>('recomp_get_config'),
        invoke<SaveOverview>('steam_save_overview', { path: s.custom_game_dir ?? null }),
      ]);
      setStatus(st);
      setArtwork(art);
      setLaunchOpt(opt);
      setRecompTools(rTools);
      setRecompCfg(rCfg);
      setSteamSaves(stSaves);
      let activeTid = saveTitleIdRef.current;
      if (s.rom_path) {
        setRomPath(s.rom_path);
        try {
          const info = await invoke<RomInfo>('recomp_inspect', { path: s.rom_path });
          setRomInfo(info);
          if (!tidEditedRef.current && /^[0-9a-fA-F]{16}$/.test(info.title_id)) {
            activeTid = info.title_id.toLowerCase();
            saveTitleIdRef.current = activeTid;
            setSaveTitleId(activeTid);
          }
        } catch {
          setRomInfo(null);
        }
      }
      invoke<SaveOverview>('recomp_save_overview', { titleId: activeTid })
        .then(setRecompSaves)
        .catch(() => setRecompSaves(null));
      setSelectedTargets(st.targets.filter((x) => x.bytes > 0).map((x) => x.id));
      if (st.steam.config) {
        const cfg = await invoke<Config28>('read_config', { path: st.steam.config });
        setConfig(cfg);
      } else {
        setConfig(null);
      }
      if (st.steam.game_dir) {
        const ms = await invoke<ModEntry[]>('list_mods', { path: st.steam.game_dir });
        setMods(ms);
      }
    } catch (e) {
      notify(String(e), 'err');
    }
  }, []);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    void listen<string>('recomp-progress', (ev) => {
      setRecompProgress(ev.payload);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handlePickRom = async () => {
    try {
      const picked = await invoke<string | null>('recomp_pick_rom');
      if (!picked) return;
      setRomPath(picked);
      const info = await invoke<RomInfo>('recomp_inspect', { path: picked });
      setRomInfo(info);
      notify(`${info.product_code} (${info.title_id})`);
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    }
  };

  const handleAutoPlay = async (fullscreen: boolean) => {
    const targetPath = romInfo?.path ?? romPath.trim();
    if (!targetPath) {
      await handlePickRom();
      return;
    }
    setBusy(true);
    setRecompProgress(romInfo?.compiled_lib ? tr.recompLaunch : tr.recompBuilding);
    try {
      const log = await invoke<string>('recomp_auto_play', {
        path: targetPath,
        fullscreen,
        lang,
      });
      if (log) setRecompLog(log);
      notify(fullscreen ? tr.recompLaunchFs : tr.recompLaunch);
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
      setRecompProgress(null);
    }
  };

  const updateSettings = async (patch: Partial<Settings>) => {
    const next = { ...settings, ...patch };
    setSettings(next);
    await invoke('set_settings', { settings: next });
  };

  const activeProtonOptions = (s: Settings = settings) => {
    const opts: string[] = [];
    if (s.fps60) opts.push('fps60');
    if (s.dinput8) opts.push('dinput8');
    if (s.mangohud) opts.push('mangohud');
    if (s.gamemode) opts.push('gamemode');
    return opts;
  };

  const handleLaunch = async (direct = false) => {
    setBusy(true);
    try {
      await invoke('run_game', { path: gameDir, direct });
      notify(tr.launchBtn);
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
    }
  };

  const handleBypass = async (nextSettings?: Settings) => {
    if (!gameDir) return;
    setBusy(true);
    try {
      await invoke('install_bypass', {
        path: gameDir,
        options: activeProtonOptions(nextSettings ?? settings),
      });
      notify(tr.statActive);
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
    }
  };

  const handleSkipIntro = async () => {
    if (!gameDir) return;
    setBusy(true);
    try {
      await invoke('skip_intro', { path: gameDir, enabled: !status?.steam.intro_skipped });
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
    }
  };

  const handleClean = async () => {
    if (!gameDir || selectedTargets.length === 0) return;
    setConfirmClean(false);
    setBusy(true);
    try {
      const freed = await invoke<number>('clean_game', { path: gameDir, targets: selectedTargets });
      notify(`${tr.freedToast} ${formatBytes(freed)}`);
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
    }
  };

  const handleSaveConfig = async () => {
    if (!status?.steam.config || !config) return;
    setBusy(true);
    try {
      await invoke<string>('save_config', { path: status.steam.config, cfg: config });
      notify(tr.cfgSaved);
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    } finally {
      setBusy(false);
    }
  };

  const handleChooseDir = async () => {
    try {
      const dir = await invoke<string>('choose_game', { path: manualDir });
      notify(dir);
      setManualDir('');
      await refreshAll();
    } catch (e) {
      notify(String(e), 'err');
    }
  };

  const handleCopy = async () => {
    await navigator.clipboard.writeText(launchOpt);
    notify(tr.copied);
  };

  const handleShortcut = async () => {
    try {
      const out = await invoke<string>('shortcut', { path: gameDir });
      notify(`${tr.shortcutCreated} ${out}`);
    } catch (e) {
      notify(String(e), 'err');
    }
  };

  const handleToggleProton = async (key: 'fps60' | 'dinput8' | 'mangohud' | 'gamemode') => {
    const next = { ...settings, [key]: !settings[key] };
    await updateSettings({ [key]: next[key] });
    if (gameDir && status?.steam.bypass_file) {
      await handleBypass(next);
    }
  };

  const selectedBytes = removableTargets
    .filter((x) => selectedTargets.includes(x.id))
    .reduce((a, b) => a + b.bytes, 0);

  const bgStyle = artwork ? { backgroundImage: `url(${artwork})` } : undefined;

  return (
    <div className="app">
      <div className="backdrop" style={bgStyle} />
      <div className="backdrop-scrim" />

      <aside className="sidebar">
        <div className="brand">
          <Logo />
          <div>
            <div className="brand-title">DropLight</div>
            <div className="brand-sub">{tr.subtitle}</div>
          </div>
        </div>
        <nav className="nav">
          {(['play', 'recomp', 'backups', 'clean', 'settings', 'mods', 'steam'] as Tab[]).map((id) => (
            <button
              key={id}
              className={`nav-btn ${tab === id ? 'active' : ''}`}
              onClick={() => setTab(id)}
            >
              <NavIcon id={id} />
              <span>{tr.tabs[id]}</span>
            </button>
          ))}
        </nav>
        <div className="sidebar-footer">
          <span className="row-sub">v0.3.0</span>
          <div className="lang-switch">
            <button className={lang === 'fr' ? 'active' : ''} onClick={() => void updateSettings({ language: 'fr' })}>
              FR
            </button>
            <button className={lang === 'en' ? 'active' : ''} onClick={() => void updateSettings({ language: 'en' })}>
              EN
            </button>
          </div>
        </div>
      </aside>

      <main className="main">
        <header className="topbar">
          <span>
            DropLight / <strong style={{ color: 'var(--accent)' }}>{tr.tabs[tab]}</strong>
          </span>
          <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
            <span className={`pill ${recompReady ? 'ok' : 'warn'}`}>
              <i className={`dot ${recompReady ? '' : 'off'}`} />
              3DS Recomp
            </span>
            <span className={`pill ${gameDir && !installing ? 'ok' : 'warn'}`}>
              <i className={`dot ${gameDir && !installing ? '' : 'off'}`} />
              {status?.steam.kind === 'flatpak'
                ? 'Steam Flatpak'
                : status?.steam.kind === 'windows'
                  ? 'Steam Windows'
                  : status?.steam.kind === 'native'
                    ? 'Steam Linux'
                    : 'Steam'}
            </span>
          </div>
        </header>

        {toast && <div className={`toast ${toast.kind}`}>{toast.msg}</div>}

        {tab === 'play' && (
          <>
            <section className="hero" style={bgStyle}>
              <div className="hero-eyebrow">{tr.heroEyebrow}</div>
              <h1>{tr.heroTitle}</h1>
              <p>{tr.heroDesc}</p>
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginBottom: 12, maxWidth: 680 }}>
                <input
                  className="input"
                  style={{ flex: 1, minWidth: 240 }}
                  placeholder={tr.recompRomPlaceholder}
                  value={romPath}
                  onChange={(e) => setRomPath(e.target.value)}
                />
                <button className="btn" disabled={busy} onClick={() => void handlePickRom()}>
                  {tr.browseBtn}
                </button>
              </div>
              <div className="hero-actions">
                <button
                  className="btn btn-primary"
                  disabled={busy}
                  onClick={() => void handleAutoPlay(false)}
                >
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                    <polygon points="6 4 20 12 6 20 6 4" />
                  </svg>
                  {!romPath.trim() && !romInfo
                    ? tr.recompSetupBtn
                    : romInfo?.compiled_lib
                      ? tr.recompLaunch
                      : tr.recompAutoPlay}
                </button>
                {(romInfo || romPath.trim()) && (
                  <button className="btn" disabled={busy} onClick={() => void handleAutoPlay(true)}>
                    {tr.recompAutoPlayFs}
                  </button>
                )}
                <button className="btn btn-ghost" disabled={busy} onClick={() => void refreshAll()}>
                  {tr.refresh}
                </button>
              </div>
              {recompProgress && (
                <div style={{ marginTop: 10 }}>
                  <span className="pill warn">{recompProgress}</span>
                </div>
              )}
            </section>

            <section className="grid-4">
              <div className="card stat-card">
                <div className="stat-label">{tr.statRecomp}</div>
                <div className="stat-val">
                  <span className={`pill ${recompReady ? 'ok' : 'warn'}`}>
                    <i className={`dot ${recompReady ? '' : 'off'}`} />
                    {recompReady ? tr.recompReady : romInfo ? tr.statRomChecked : tr.soonBadge}
                  </span>
                </div>
              </div>
              <div className="card stat-card">
                <div className="stat-label">{tr.statDisplay}</div>
                <div className="stat-val">
                  <span className="pill ok">
                    {recompCfg
                      ? `${recompCfg.resolution}x · ${recompCfg.filter.toUpperCase()}`
                      : '3x · FXAA'}
                  </span>
                </div>
              </div>
              <div className="card stat-card">
                <div className="stat-label">{tr.statControls}</div>
                <div className="stat-val">
                  <span className={`pill ${recompCfg?.no_touch_controls ? 'ok' : 'warn'}`}>
                    {recompCfg?.no_touch_controls ? tr.statNoTouch : tr.statStandard}
                  </span>
                </div>
              </div>
              <div className="card stat-card">
                <div className="stat-label">{tr.statGame}</div>
                <div className="stat-val">
                  <span className={`pill ${gameDir && !installing ? 'ok' : installing ? 'warn' : 'bad'}`}>
                    <i className={`dot ${gameDir && !installing ? '' : 'off'}`} />
                    {installing ? tr.statInstalling : gameDir ? tr.statFound : tr.statMissing}
                  </span>
                </div>
              </div>
            </section>

            <section className="card">
              <h2 className="card-title">{tr.sourceTitle}</h2>
              <div className="grid-2">
                <div
                  className="card"
                  style={{
                    cursor: 'pointer',
                    borderColor: recompReady ? 'rgba(94, 234, 212, 0.35)' : 'rgba(253, 230, 138, 0.35)',
                  }}
                  onClick={() => setTab('recomp')}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                    <strong>{tr.sourceRecompTitle}</strong>
                    <span className={`pill ${recompReady ? 'ok' : 'warn'}`}>
                      {recompReady ? tr.recompReady : tr.soonBadge}
                    </span>
                  </div>
                  <div className="row-sub" style={{ marginTop: 6 }}>{tr.sourceRecompDesc}</div>
                </div>
                <div className="card" style={{ borderColor: gameDir && !installing ? 'rgba(253, 230, 138, 0.28)' : undefined }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                    <strong>{tr.sourceSteamTitle}</strong>
                    <span className={`pill ${gameDir && !installing ? 'ok' : 'warn'}`}>
                      {installing ? tr.statInstalling : gameDir ? tr.statActive : tr.soonBadge}
                    </span>
                  </div>
                  <div className="row-sub" style={{ marginTop: 6 }}>{tr.sourceSteamDesc}</div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 12 }}>
                    <button className="btn" disabled={!gameDir || busy} onClick={() => void handleLaunch(false)}>
                      {tr.launchBtn}
                    </button>
                    {status?.platform === 'windows' && (
                      <button className="btn btn-ghost" disabled={!gameDir || busy} onClick={() => void handleLaunch(true)}>
                        {tr.launchDirectBtn}
                      </button>
                    )}
                    <button className="btn btn-ghost" onClick={() => setTab('clean')}>
                      {tr.openCleanBtn}
                      {gameDir && !installing
                        ? reclaimable > 0
                          ? ` (${formatBytes(reclaimable)})`
                          : ` · ${tr.statCleaned}`
                        : ''}
                    </button>
                  </div>
                </div>
              </div>
            </section>

            <section className="card">
              <h2 className="card-title">{tr.quickTitle}</h2>
              <div className="row">
                <div>
                  <div>{tr.skipIntroLabel}</div>
                  <div className="row-sub">{tr.skipIntroDesc}</div>
                </div>
                <button
                  className={`toggle ${status?.steam.intro_skipped ? 'on' : ''}`}
                  disabled={!gameDir || busy}
                  onClick={() => void handleSkipIntro()}
                >
                  <span className="toggle-knob" />
                </button>
              </div>
              <div className="row">
                <div>
                  <div>{tr.fpsPresetLabel}</div>
                  <div className="row-sub">{tr.fpsPresetDesc}</div>
                </div>
                <button
                  className={`toggle ${settings.fps60 ? 'on' : ''}`}
                  onClick={() => void handleToggleProton('fps60')}
                >
                  <span className="toggle-knob" />
                </button>
              </div>
              <div className="row">
                <div>
                  <div>{tr.bypassLabel}</div>
                  <div className="row-sub">{tr.bypassDesc}</div>
                </div>
                <button className="btn" disabled={!gameDir || busy} onClick={() => void handleBypass()}>
                  {tr.applyBtn}
                </button>
              </div>
            </section>
          </>
        )}

        {tab === 'recomp' && (
          <>
            <div>
              <h1 className="page-title">{tr.recompTitle}</h1>
              <p className="page-desc">{tr.recompDesc}</p>
            </div>
            <div className="card">
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginBottom: 12 }}>
                <input
                  className="input"
                  style={{ flex: 1, minWidth: 260 }}
                  placeholder={tr.recompRomPlaceholder}
                  value={romPath}
                  onChange={(e) => setRomPath(e.target.value)}
                />
                <button className="btn" disabled={busy} onClick={() => void handlePickRom()}>
                  {tr.browseBtn}
                </button>
                <button
                  className="btn"
                  disabled={!romPath.trim() || busy}
                  onClick={() =>
                    void invoke<RomInfo>('recomp_inspect', { path: romPath })
                      .then((info) => {
                        setRomInfo(info);
                        notify(`${info.product_code} (${info.title_id})`);
                      })
                      .catch((e) => notify(String(e), 'err'))
                  }
                >
                  {tr.recompInspect}
                </button>
              </div>
              {romInfo && (
                <div className="chip-row">
                  <span className="pill ok">{romInfo.product_code}</span>
                  <span className="pill">{romInfo.title_id}</span>
                  <span className="pill">{romInfo.format}</span>
                  <span className={`pill ${romInfo.decrypted ? 'ok' : 'bad'}`}>
                    {romInfo.decrypted ? 'NoCrypto OK' : 'Encrypted'}
                  </span>
                  <span className={`pill ${romInfo.compiled_lib ? 'ok' : 'warn'}`}>
                    {romInfo.compiled_lib ? tr.recompReady : tr.recompNotBuilt}
                  </span>
                </div>
              )}
              <div className="chip-row" style={{ marginTop: 4 }}>
                <span className={`pill ${recompTools?.recomp_bin ? 'ok' : 'warn'}`}>
                  3dsrecomp: {recompTools?.recomp_bin ? 'OK' : 'Auto'}
                </span>
                <span className={`pill ${recompTools?.zakuro_bin ? 'ok' : 'warn'}`}>
                  zakuro: {recompTools?.zakuro_bin ? 'OK' : 'Auto'}
                </span>
                <span className={`pill ${recompTools?.c_compiler ? 'ok' : 'warn'}`}>
                  C: {recompTools?.c_compiler ?? 'Auto (Zig)'}
                </span>
              </div>
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 8 }}>
                <button
                  className="btn btn-primary"
                  disabled={(!romInfo && !romPath.trim()) || busy}
                  onClick={() => void handleAutoPlay(false)}
                >
                  {romInfo?.compiled_lib ? tr.recompLaunch : tr.recompAutoPlay}
                </button>
                <button
                  className="btn"
                  disabled={(!romInfo && !romPath.trim()) || busy}
                  onClick={() => void handleAutoPlay(true)}
                >
                  {tr.recompLaunchFs}
                </button>
                <button
                  className="btn"
                  disabled={(!romInfo && !romPath.trim()) || busy}
                  onClick={() => {
                    const p = romInfo?.path ?? romPath.trim();
                    setBusy(true);
                    setRecompProgress('Analyzing ROM…');
                    void invoke<string>('recomp_analyze', { path: p })
                      .then((txt) => setRecompLog(txt))
                      .catch((e) => notify(String(e), 'err'))
                      .finally(() => {
                        setBusy(false);
                        setRecompProgress(null);
                      });
                  }}
                >
                  {tr.recompAnalyze}
                </button>
                <button
                  className="btn"
                  disabled={(!romInfo && !romPath.trim()) || busy}
                  onClick={() => {
                    const p = romInfo?.path ?? romPath.trim();
                    setBusy(true);
                    setRecompProgress(tr.recompBuilding);
                    notify(tr.recompBuilding);
                    void invoke<string>('recomp_build', { path: p })
                      .then((txt) => {
                        setRecompLog(txt);
                        return refreshAll();
                      })
                      .catch((e) => notify(String(e), 'err'))
                      .finally(() => {
                        setBusy(false);
                        setRecompProgress(null);
                      });
                  }}
                >
                  {tr.recompBuild}
                </button>
              </div>
              {recompProgress && (
                <div style={{ marginTop: 10 }}>
                  <span className="pill warn">{recompProgress}</span>
                </div>
              )}
              {recompLog && (
                <pre className="code-box" style={{ marginTop: 12, whiteSpace: 'pre-wrap', maxHeight: 220, overflow: 'auto' }}>
                  {recompLog}
                </pre>
              )}
            </div>

            {recompCfg && (
              <div className="card">
                <h2 className="card-title">{tr.recompGfxTitle}</h2>
                <div className="stat-label">{tr.recompRes}</div>
                <div className="chip-row" style={{ marginTop: 6 }}>
                  {[1, 2, 3, 4, 5, 6].map((n) => (
                    <button
                      key={n}
                      className={`btn ${recompCfg.resolution === n ? 'btn-primary' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, resolution: n })}
                    >
                      {n}x ({n * 400}×{n * 240})
                    </button>
                  ))}
                </div>

                <div className="stat-label">{tr.recompFilter}</div>
                <div className="chip-row" style={{ marginTop: 6 }}>
                  {([
                    ['fxaa', 'FXAA'],
                    ['smooth', 'Smooth'],
                    ['sharp', 'Sharp'],
                    ['pixels', 'Pixels'],
                  ] as const).map(([val, label]) => (
                    <button
                      key={val}
                      className={`btn ${recompCfg.filter === val ? 'btn-primary' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, filter: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                <div className="stat-label">{tr.recompLayout}</div>
                <div className="chip-row" style={{ marginTop: 6 }}>
                  {([
                    ['fused_pc', lang === 'fr' ? '1 écran fusionné (PC HUD)' : 'Fused 1-screen (PC HUD)'],
                    ['single_hud', lang === 'fr' ? '1 écran + Mini-HUD' : '1 screen + Mini-HUD'],
                    ['top_only', lang === 'fr' ? '1 écran pur' : 'Top screen only'],
                    ['large_top', lang === 'fr' ? 'Grand haut + bas' : 'Large top + bottom'],
                    ['stacked', lang === 'fr' ? '2 écrans empilés' : 'Stacked (2 screens)'],
                    ['side_by_side', lang === 'fr' ? 'Côte à côte' : 'Side by side'],
                  ] as const).map(([val, label]) => (
                    <button
                      key={val}
                      className={`btn ${recompCfg.layout === val ? 'btn-primary' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, layout: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                <div className="stat-label">{tr.recompShape}</div>
                <div className="chip-row" style={{ marginTop: 6 }}>
                  {([
                    ['console', 'Console (5:3)'],
                    ['wide16x9', '16:9 Widescreen'],
                    ['wide21x9', '21:9 Ultrawide'],
                  ] as const).map(([val, label]) => (
                    <button
                      key={val}
                      className={`btn ${recompCfg.top_shape === val ? 'btn-primary' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, top_shape: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                <div className="stat-label">{tr.recompLang}</div>
                <div className="chip-row" style={{ marginTop: 6 }}>
                  {([
                    ['french', 'Français'],
                    ['english', 'English'],
                    ['german', 'Deutsch'],
                    ['spanish', 'Español'],
                    ['italian', 'Italiano'],
                    ['japanese', '日本語'],
                  ] as const).map(([val, label]) => (
                    <button
                      key={val}
                      className={`btn ${recompCfg.language === val ? 'btn-primary' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, language: val })}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                {([
                  ['frame_interpolation', tr.recompInterp],
                  ['no_touch_controls', tr.recompNoTouch],
                  ['texture_packs', tr.recompTextures],
                  ['show_fps', tr.recompShowFps],
                ] as const).map(([key, label]) => (
                  <div className="row" key={key}>
                    <span>{label}</span>
                    <button
                      className={`toggle ${recompCfg[key] ? 'on' : ''}`}
                      onClick={() => setRecompCfg({ ...recompCfg, [key]: !recompCfg[key] })}
                    >
                      <span className="toggle-knob" />
                    </button>
                  </div>
                ))}

                <div className="slider-row">
                  <span>{tr.recompVolume}</span>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={Math.round(recompCfg.volume * 100)}
                    onChange={(e) => setRecompCfg({ ...recompCfg, volume: Number(e.target.value) / 100 })}
                  />
                  <span className="pill warn">{Math.round(recompCfg.volume * 100)}%</span>
                </div>

                <div style={{ marginTop: 14 }}>
                  <button
                    className="btn btn-primary"
                    disabled={busy}
                    onClick={() =>
                      void invoke<string>('recomp_save_config', { cfg: recompCfg })
                        .then(() => notify(tr.recompSavedCfg))
                        .catch((e) => notify(String(e), 'err'))
                    }
                  >
                    {tr.recompSaveCfg}
                  </button>
                </div>
              </div>
            )}

            <div className="card">
              <h2 className="card-title">{tr.recompControlsTitle}</h2>
              {tr.recompControlsList.map((line) => (
                <div className="row" key={line}>
                  <span className="row-sub" style={{ color: 'var(--text-soft)' }}>{line}</span>
                </div>
              ))}
            </div>

            <div className="card">
              <h2 className="card-title">{tr.recompPathsTitle}</h2>
              <div className="grid-2" style={{ marginBottom: 10 }}>
                <input
                  className="input"
                  placeholder={tr.recompBinPlaceholder}
                  value={recompBinInput}
                  onChange={(e) => setRecompBinInput(e.target.value)}
                />
                <input
                  className="input"
                  placeholder={tr.zakuroBinPlaceholder}
                  value={zakuroBinInput}
                  onChange={(e) => setZakuroBinInput(e.target.value)}
                />
              </div>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                <button
                  className="btn"
                  disabled={busy}
                  onClick={() =>
                    void updateSettings({
                      recomp_bin: recompBinInput.trim() || null,
                      zakuro_bin: zakuroBinInput.trim() || null,
                    })
                      .then(() => refreshAll())
                      .then(() => notify(tr.recompSavedCfg))
                      .catch((e) => notify(String(e), 'err'))
                  }
                >
                  {tr.recompSavePaths}
                </button>
                <span className={`pill ${recompTools?.recomp_bin ? 'ok' : 'warn'}`}>
                  3dsrecomp: {recompTools?.recomp_bin ? tr.statFound : tr.statMissing}
                </span>
                <span className={`pill ${recompTools?.zakuro_bin ? 'ok' : 'warn'}`}>
                  zakuro: {recompTools?.zakuro_bin ? tr.statFound : tr.statMissing}
                </span>
              </div>
            </div>
          </>
        )}

        {tab === 'clean' && (
          <>
            <div>
              <h1 className="page-title">{tr.cleanTitle}</h1>
              <p className="page-desc">{tr.cleanDesc}</p>
            </div>
            <div className="grid-2">
              <div className="card stat-card">
                <div className="stat-label">{tr.cleanDiskFree}</div>
                <div className="stat-val">{formatBytes(status?.free_bytes ?? 0)}</div>
              </div>
              <div className="card stat-card">
                <div className="stat-label">{tr.cleanDiskAfter}</div>
                <div className="stat-val">{formatBytes((status?.free_bytes ?? 0) + selectedBytes)}</div>
                <div className="bar-track">
                  <div
                    className="bar-fill"
                    style={{
                      width: `${!gameDir || installing ? 0 : Math.min(100, reclaimable > 0 ? (selectedBytes / reclaimable) * 100 : 100)}%`,
                    }}
                  />
                </div>
              </div>
            </div>
            <div className="card">
              {installing ? (
                <div className="row" style={{ gap: 12 }}>
                  <div className="pill warn">{tr.cleanInstalling}</div>
                  <button className="btn btn-ghost" onClick={() => void refreshAll()}>
                    {tr.refresh}
                  </button>
                </div>
              ) : !gameDir ? (
                <div className="row" style={{ gap: 12 }}>
                  <div className="pill bad">{tr.cleanMissing}</div>
                  <button className="btn btn-ghost" onClick={() => void refreshAll()}>
                    {tr.refresh}
                  </button>
                </div>
              ) : removableTargets.length === 0 ? (
                <div className="pill ok">{tr.cleanEmpty}</div>
              ) : (
                <>
                  {removableTargets.map((item) => {
                    const checked = selectedTargets.includes(item.id);
                    return (
                      <label className="row" key={item.id} style={{ cursor: 'pointer' }}>
                        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                          <input
                            type="checkbox"
                            checked={checked}
                            onChange={() =>
                              setSelectedTargets((prev) =>
                                checked ? prev.filter((x) => x !== item.id) : [...prev, item.id],
                              )
                            }
                          />
                          <span>{item.label}</span>
                        </div>
                        <span className="pill bad">{formatBytes(item.bytes)}</span>
                      </label>
                    );
                  })}
                  <div style={{ marginTop: 14 }}>
                    <button
                      className="btn btn-danger"
                      disabled={selectedTargets.length === 0 || busy}
                      onClick={() => setConfirmClean(true)}
                    >
                      {tr.cleanBtn} ({formatBytes(selectedBytes)})
                    </button>
                  </div>
                </>
              )}
            </div>
            <div className="card">
              <h2 className="card-title">{tr.cleanProtectedTitle}</h2>
              <div className="chip-row" style={{ marginBottom: 0 }}>
                {(status?.protected ?? []).map((p) => (
                  <span className="pill ok" key={p}>
                    {p}
                  </span>
                ))}
              </div>
            </div>
            <div className="warn-box">{tr.cleanWarn}</div>
          </>
        )}

        {tab === 'settings' && (
          <>
            <div>
              <h1 className="page-title">{tr.cfgTitle}</h1>
              <p className="page-desc">{tr.cfgDesc}</p>
            </div>
            {!config ? (
              <div className="card">{tr.cfgMissing}</div>
            ) : (
              <div className="card">
                <h2 className="card-title">{tr.cfgRes}</h2>
                <div className="chip-row">
                  {RES_PRESETS.map(([w, h]) => (
                    <button
                      key={`${w}x${h}`}
                      className={`btn ${config.width === w && config.height === h ? 'btn-primary' : ''}`}
                      onClick={() => setConfig({ ...config, width: w, height: h })}
                    >
                      {w}×{h}
                    </button>
                  ))}
                </div>
                <div className="grid-2" style={{ marginBottom: 16 }}>
                  <label>
                    <div className="stat-label">{tr.cfgWidth}</div>
                    <input
                      className="input"
                      type="number"
                      value={config.width}
                      onChange={(e) => setConfig({ ...config, width: Number(e.target.value) })}
                    />
                  </label>
                  <label>
                    <div className="stat-label">{tr.cfgHeight}</div>
                    <input
                      className="input"
                      type="number"
                      value={config.height}
                      onChange={(e) => setConfig({ ...config, height: Number(e.target.value) })}
                    />
                  </label>
                </div>
                <label style={{ display: 'block', marginBottom: 18 }}>
                  <div className="stat-label">{tr.cfgDisplayMode}</div>
                  <input
                    className="input"
                    type="number"
                    min={0}
                    max={5}
                    style={{ maxWidth: 160 }}
                    value={config.display_mode}
                    onChange={(e) => setConfig({ ...config, display_mode: Number(e.target.value) })}
                  />
                </label>
                <h2 className="card-title">{tr.cfgVolumes}</h2>
                {config.volumes.map((val, idx) => (
                  <div className="slider-row" key={idx}>
                    <span>
                      {tr.cfgChannel} {idx + 1}
                    </span>
                    <input
                      type="range"
                      min={0}
                      max={10}
                      value={val}
                      onChange={(e) => {
                        const volumes = [...config.volumes] as [number, number, number, number];
                        volumes[idx] = Number(e.target.value);
                        setConfig({ ...config, volumes });
                      }}
                    />
                    <span className="pill warn">{val}</span>
                  </div>
                ))}
                <div style={{ marginTop: 18 }}>
                  <button className="btn btn-primary" disabled={busy} onClick={() => void handleSaveConfig()}>
                    {tr.cfgSave}
                  </button>
                </div>
              </div>
            )}
          </>
        )}

        {tab === 'mods' && (
          <>
            <div>
              <h1 className="page-title">{tr.modsTitle}</h1>
              <p className="page-desc">{tr.modsDesc}</p>
            </div>
            <div className="card">
              <h2 className="card-title">{tr.protonTitle}</h2>
              <div className="row">
                <div>{tr.skipIntroLabel}</div>
                <button
                  className={`toggle ${status?.steam.intro_skipped ? 'on' : ''}`}
                  disabled={!gameDir || busy}
                  onClick={() => void handleSkipIntro()}
                >
                  <span className="toggle-knob" />
                </button>
              </div>
              {([
                ['fps60', tr.fpsPresetLabel],
                ['dinput8', tr.dinput8Label],
                ['mangohud', tr.mangohudLabel],
                ['gamemode', tr.gamemodeLabel],
              ] as const).map(([key, label]) => (
                <div className="row" key={key}>
                  <div>{label}</div>
                  <button
                    className={`toggle ${settings[key] ? 'on' : ''}`}
                    onClick={() => void handleToggleProton(key)}
                  >
                    <span className="toggle-knob" />
                  </button>
                </div>
              ))}
              <div style={{ marginTop: 12 }}>
                <button className="btn" disabled={!gameDir || busy} onClick={() => void handleBypass()}>
                  {tr.protonSave}
                </button>
              </div>
            </div>

            <div className="card">
              <h2 className="card-title">{tr.localModsTitle}</h2>
              <div className="warn-box" style={{ marginBottom: 12 }}>
                {tr.modNote}
              </div>
              <div style={{ display: 'flex', gap: 8, marginBottom: 12, flexWrap: 'wrap' }}>
                <input
                  className="input"
                  style={{ flex: 1, minWidth: 220 }}
                  placeholder={tr.importModPlaceholder}
                  value={importPath}
                  onChange={(e) => setImportPath(e.target.value)}
                />
                <button
                  className="btn"
                  disabled={!gameDir || !importPath.trim()}
                  onClick={() =>
                    void invoke('import_mod', { path: gameDir, source: importPath })
                      .then(() => {
                        setImportPath('');
                        return refreshAll();
                      })
                      .catch((e) => notify(String(e), 'err'))
                  }
                >
                  {tr.importModBtn}
                </button>
                <button
                  className="btn"
                  disabled={!gameDir}
                  onClick={() =>
                    void invoke('install_starter_mod', { path: gameDir })
                      .then(() => refreshAll())
                      .catch((e) => notify(String(e), 'err'))
                  }
                >
                  {tr.installStarter}
                </button>
              </div>
              {mods.length === 0 ? (
                <div className="row-sub">{tr.noLocalMods}</div>
              ) : (
                mods.map((m) => (
                  <div className="row" key={m.name}>
                    <span>{m.name}</span>
                    <button
                      className={`btn ${m.disabled ? '' : 'btn-ghost'}`}
                      onClick={() =>
                        void invoke('toggle_mod', { path: gameDir, name: m.name })
                          .then(() => refreshAll())
                          .catch((e) => notify(String(e), 'err'))
                      }
                    >
                      {m.disabled ? tr.statOff : tr.statActive}
                    </button>
                  </div>
                ))
              )}
            </div>

            <div className="card">
              <h2 className="card-title">{tr.communityTitle}</h2>
              {COMMUNITY_MODS.map((m) => (
                <div className="row" key={m.url}>
                  <div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                      <strong>{m.name}</strong>
                      <span className="pill warn">{m.tag}</span>
                    </div>
                    <div className="row-sub">{lang === 'fr' ? m.descFr : m.descEn}</div>
                  </div>
                  <button
                    className="btn"
                    onClick={() => void invoke('open_item', { value: m.url, url: true })}
                  >
                    {tr.openLink}
                  </button>
                </div>
              ))}
            </div>
          </>
        )}

        {tab === 'backups' && (() => {
          const isSteam = saveTab === 'steam';
          const ov = isSteam ? steamSaves : recompSaves;
          const canAct = isSteam ? Boolean(ov?.save_dir) : Boolean(ov?.save_dir);
          const hasFiles = (ov?.files.length ?? 0) > 0;
          return (
            <>
              <div>
                <h1 className="page-title">{tr.bkTitle}</h1>
                <p className="page-desc">{tr.bkDesc}</p>
              </div>

              <div className="chip-row" style={{ marginBottom: 0 }}>
                <button
                  className={`btn ${!isSteam ? 'btn-primary' : ''}`}
                  onClick={() => setSaveTab('recomp')}
                >
                  {tr.bkRecompTab}
                </button>
                <button
                  className={`btn ${isSteam ? 'btn-primary' : ''}`}
                  onClick={() => setSaveTab('steam')}
                >
                  {tr.bkSteamTab}
                </button>
              </div>

              <div className="card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10, flexWrap: 'wrap', marginBottom: 10 }}>
                  <div>
                    <div className="stat-label">{tr.bkDirLabel}</div>
                    <div className="code-box" style={{ marginTop: 6 }}>{ov?.save_dir ?? '—'}</div>
                  </div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    {ov?.save_dir && (
                      <button
                        className="btn btn-ghost"
                        onClick={() => void invoke('open_item', { value: ov.save_dir, url: false })}
                      >
                        {tr.openFolder}
                      </button>
                    )}
                    <button
                      className="btn btn-primary"
                      disabled={!hasFiles || busy}
                      onClick={() => {
                        setBusy(true);
                        const p = isSteam
                          ? invoke<string>('create_snapshot', { path: gameDir ?? '' })
                          : invoke<TransferResult>('create_recomp_snapshot', { titleId: saveTitleId });
                        void p
                          .then(() => refreshAll())
                          .then(() => notify(tr.bkCreate))
                          .catch((e) => notify(String(e), 'err'))
                          .finally(() => setBusy(false));
                      }}
                    >
                      {tr.bkCreate}
                    </button>
                  </div>
                </div>

                {!isSteam && (
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 12, flexWrap: 'wrap' }}>
                    <span className="row-sub">{tr.bkTitleIdLabel}</span>
                    <input
                      className="input"
                      style={{ maxWidth: 220 }}
                      value={saveTitleId}
                      onChange={(e) => {
                        tidEditedRef.current = true;
                        saveTitleIdRef.current = e.target.value;
                        setSaveTitleId(e.target.value);
                      }}
                    />
                    <button
                      className="btn"
                      onClick={() =>
                        void invoke<SaveOverview>('recomp_save_overview', { titleId: saveTitleId })
                          .then((res) => {
                            setRecompSaves(res);
                            notify(`Title ID ${res.title_id}`);
                          })
                          .catch((e) => notify(String(e), 'err'))
                      }
                    >
                      {tr.bkApplyTid}
                    </button>
                  </div>
                )}

                <h2 className="card-title" style={{ marginTop: 6 }}>
                  {tr.bkFilesTitle} ({ov?.files.length ?? 0} · {formatBytes(ov?.total_bytes ?? 0)})
                </h2>
                {!ov || ov.files.length === 0 ? (
                  <div className="row-sub">{tr.bkNoFiles}</div>
                ) : (
                  ov.files.map((f) => (
                    <div className="row" key={f.name}>
                      <span>{f.name}</span>
                      <span className="pill ok">{formatBytes(f.bytes)}</span>
                    </div>
                  ))
                )}
              </div>

              <div className="grid-2">
                <div className="card">
                  <h2 className="card-title">{tr.bkDumpTitle}</h2>
                  <div className="row-sub" style={{ marginBottom: 10 }}>
                    {ov?.default_export_dir ?? ''}
                  </div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    <input
                      className="input"
                      style={{ flex: 1, minWidth: 180 }}
                      placeholder={tr.bkDumpPlaceholder}
                      value={exportDir}
                      onChange={(e) => setExportDir(e.target.value)}
                    />
                    <button
                      className="btn btn-primary"
                      disabled={!hasFiles || busy}
                      onClick={() => {
                        setBusy(true);
                        const call = isSteam
                          ? invoke<TransferResult>('export_steam_saves', {
                              path: gameDir,
                              destDir: exportDir.trim() || null,
                            })
                          : invoke<TransferResult>('export_recomp_saves', {
                              titleId: saveTitleId,
                              destDir: exportDir.trim() || null,
                            });
                        void call
                          .then((res) => notify(`${tr.bkDumpDone} ${res.path} (${res.files})`))
                          .catch((e) => notify(String(e), 'err'))
                          .finally(() => setBusy(false));
                      }}
                    >
                      {tr.bkDumpBtn}
                    </button>
                  </div>
                </div>

                <div className="card">
                  <h2 className="card-title">{tr.bkImportTitle}</h2>
                  <div className="row-sub" style={{ marginBottom: 10 }}>{tr.bkImportNote}</div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    <input
                      className="input"
                      style={{ flex: 1, minWidth: 180 }}
                      placeholder={tr.bkImportPlaceholder}
                      value={importSaveDir}
                      onChange={(e) => setImportSaveDir(e.target.value)}
                    />
                    <button
                      className="btn"
                      disabled={!canAct || !importSaveDir.trim() || busy}
                      onClick={() => {
                        setBusy(true);
                        const call = isSteam
                          ? invoke<TransferResult>('import_steam_saves', {
                              path: gameDir,
                              srcDir: importSaveDir,
                            })
                          : invoke<TransferResult>('import_recomp_saves', {
                              titleId: saveTitleId,
                              srcDir: importSaveDir,
                            });
                        void call
                          .then((res) => {
                            setImportSaveDir('');
                            notify(`${tr.bkImportDone} ${res.files} fichier(s)`);
                            return refreshAll();
                          })
                          .catch((e) => notify(String(e), 'err'))
                          .finally(() => setBusy(false));
                      }}
                    >
                      {tr.bkImportBtn}
                    </button>
                  </div>
                </div>
              </div>

              <div className="card">
                <h2 className="card-title">{tr.bkSnapshotsTitle}</h2>
                {!ov || ov.backups.length === 0 ? (
                  <div className="row-sub">{tr.bkEmpty}</div>
                ) : (
                  ov.backups.map((b) => (
                    <div className="row" key={b.path}>
                      <div>
                        <div>{b.name}</div>
                        <div className="row-sub">{formatBytes(b.bytes)}</div>
                      </div>
                      <div style={{ display: 'flex', gap: 8 }}>
                        <button
                          className="btn"
                          disabled={busy}
                          onClick={() => {
                            setBusy(true);
                            const call = isSteam
                              ? invoke('restore_backup', { path: gameDir ?? '', target: b.path })
                              : invoke('restore_recomp_backup', { titleId: saveTitleId, target: b.path });
                            void call
                              .then(() => refreshAll())
                              .then(() => notify(tr.bkRestored))
                              .catch((e) => notify(String(e), 'err'))
                              .finally(() => setBusy(false));
                          }}
                        >
                          {tr.bkRestore}
                        </button>
                        <button
                          className="btn btn-danger"
                          disabled={busy}
                          onClick={() => {
                            setBusy(true);
                            const call = isSteam
                              ? invoke('delete_backup', { path: gameDir ?? '', target: b.path })
                              : invoke('delete_recomp_backup', { titleId: saveTitleId, target: b.path });
                            void call
                              .then(() => refreshAll())
                              .then(() => notify(tr.bkDeleted))
                              .catch((e) => notify(String(e), 'err'))
                              .finally(() => setBusy(false));
                          }}
                        >
                          {tr.bkDelete}
                        </button>
                      </div>
                    </div>
                  ))
                )}
              </div>
            </>
          );
        })()}

        {tab === 'steam' && (
          <>
            <div>
              <h1 className="page-title">{tr.steamTitle}</h1>
              <p className="page-desc">{tr.steamDesc}</p>
            </div>
            <div className="card">
              <div className="row">
                <span className="row-sub">{tr.steamKind}</span>
                <span className="pill ok">{status?.steam.kind ?? 'unknown'}</span>
              </div>
              <div className="row">
                <span className="row-sub">{tr.steamRoot}</span>
                <span className="code-box">{status?.steam.root ?? '—'}</span>
              </div>
              <div className="row">
                <span className="row-sub">{tr.steamGameDir}</span>
                <span className="code-box">{gameDir ?? '—'}</span>
              </div>
              <div className="row">
                <span className="row-sub">{tr.steamSaveDir}</span>
                <span className="code-box">{status?.steam.save_dir ?? '—'}</span>
              </div>
              <div style={{ display: 'flex', gap: 8, marginTop: 14 }}>
                <input
                  className="input"
                  placeholder={tr.steamManualPlaceholder}
                  value={manualDir}
                  onChange={(e) => setManualDir(e.target.value)}
                />
                <button className="btn" disabled={!manualDir.trim()} onClick={() => void handleChooseDir()}>
                  {tr.steamApplyDir}
                </button>
              </div>
            </div>
            <div className="card">
              <h2 className="card-title">{tr.steamLaunchOpt}</h2>
              <div className="code-box">{launchOpt}</div>
              <div style={{ display: 'flex', gap: 8, marginTop: 12, flexWrap: 'wrap' }}>
                <button className="btn" onClick={() => void handleCopy()}>
                  {tr.copy}
                </button>
                <button className="btn" disabled={!gameDir} onClick={() => void handleShortcut()}>
                  {tr.createShortcut}
                </button>
                {gameDir && (
                  <button
                    className="btn btn-ghost"
                    onClick={() => void invoke('open_item', { value: gameDir, url: false })}
                  >
                    {tr.openFolder}
                  </button>
                )}
              </div>
            </div>
          </>
        )}
      </main>

      {confirmClean && (
        <div className="modal-backdrop">
          <div className="modal">
            <h2 className="card-title">{tr.confirmTitle}</h2>
            <p className="row-sub">{tr.confirmBody}</p>
            <ul>
              {selectedTargets.map((id) => {
                const item = removableTargets.find((x) => x.id === id);
                return (
                  <li key={id}>
                    {item?.label ?? id} ({formatBytes(item?.bytes ?? 0)})
                  </li>
                );
              })}
            </ul>
            <div className="warn-box" style={{ marginBottom: 14 }}>
              {tr.cleanWarn}
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
              <button className="btn" onClick={() => setConfirmClean(false)}>
                {tr.cancel}
              </button>
              <button className="btn btn-danger" onClick={() => void handleClean()}>
                {tr.confirmDelete}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
