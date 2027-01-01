/// TypeScript interfaces for Ibuprofen Loader

/// 一个可注入的「组件单元」= 内容类型 + 游戏版本目录。
export interface ComponentItem {
  kind: string;       // "mods" | "config" | "resourcepacks"
  version: string;    // "1.21.11"
  cacheDir: string;   // "V_1_21_11"
  loader: string;     // "forge" | "neoforge"
  path: string;       // 组件库内该版本目录的绝对路径
  fileCount: number;
  size: number;
}

/// 目标游戏版本选项（与后端 ibuprofen-core 的版本矩阵保持一致）。
export interface GameVersionOption {
  version: string;
  loader: string;
  cacheDir: string;
}

/// 支持的网易游戏版本（Forge：≤1.21.0；NeoForge：≥1.21.8）。
export const GAME_VERSIONS: GameVersionOption[] = [
  { version: "1.12.2", loader: "forge", cacheDir: "V_1_12_2" },
  { version: "1.20.1", loader: "forge", cacheDir: "V_1_20" },
  { version: "1.21.0", loader: "forge", cacheDir: "V_1_21" },
  { version: "1.21.8", loader: "neoforge", cacheDir: "V_1_21_8" },
  { version: "1.21.10", loader: "neoforge", cacheDir: "V_1_21_10" },
  { version: "1.21.11", loader: "neoforge", cacheDir: "V_1_21_11" },
];

/// 注入请求（目标版本 + 勾选组件）。
export interface InjectRequest {
  downloadRoot: string;
  version: string;
  components: SelectedComponent[];
}

export interface SelectedComponent {
  kind: string;  // "mods" | "config" | "resourcepacks"
  path: string;  // 组件库内该版本目录的绝对路径
}

/// 注入结果。
export interface InjectResult {
  success: boolean;
  message: string;
  targetVersion?: string;
  cacheDir?: string;
  loader?: string;
  copiedFiles: number;
  removedOfficialMods: number;
  /** 已替换的第三方网易 mod jar 名（未注入 mods 时无）。 */
  neteaseMod?: string;
}

export interface GamePathResult {
  path?: string;
  error?: string;
}

export type ConnectionStatus = {
  status: 'checking' | 'connected' | 'disconnected' | 'limited';
  message: string;
};

export interface WebsiteCheckResult {
  reachable: boolean;
  error?: string;
}

// App settings (minimal for loader)
export interface AppSettings {
  componentsDir: string;
  autoBackup: boolean;
  manualGamePath?: string;
  theme: 'light' | 'dark' | 'auto';
}

// ===== MCIM / Modrinth 资源获取 =====

/// 搜索命中的单个模组。
export interface McimSearchHit {
  slug: string;
  title: string;
  description: string;
  author: string;
  downloads: number;
  iconUrl?: string;
}

/// 搜索响应。
export interface McimSearchResponse {
  hits: McimSearchHit[];
  totalHits: number;
}

/// 版本里的文件条目。
export interface McimFile {
  url: string;
  filename: string;
  size: number;
  primary: boolean;
}

/// 模组的单个版本。
export interface McimVersion {
  id: string;
  name: string;
  versionNumber: string;
  gameVersions: string[];
  loaders: string[];
  files: McimFile[];
  datePublished: string;
  versionType: string;
}
