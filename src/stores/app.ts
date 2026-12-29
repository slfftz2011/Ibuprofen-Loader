// Pinia store for app state management
import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type {
  ConnectionStatus,
  ComponentItem,
  WebsiteCheckResult,
  InjectResult,
  GameVersionOption,
} from "../types";
import { GAME_VERSIONS } from "../types";
import * as api from "../api/tauri";

export const useAppStore = defineStore("app", () => {
  // State
  const gamePath = ref<string | null>(null);      // 网易下载根目录（\MCLDownload）
  const networkStatus = ref<ConnectionStatus>({ status: 'checking', message: '检测中...' });
  const githubStatus = ref<WebsiteCheckResult>({ reachable: false, error: '检测中...' });
  const components = ref<ComponentItem[]>([]);
  const selectedPaths = ref<string[]>([]);        // 勾选组件的 path（多选）
  const targetVersion = ref<string>(GAME_VERSIONS[GAME_VERSIONS.length - 1].version); // 默认最新
  const isLoading = ref(false);
  const error = ref<string | null>(null);

  const isInjecting = ref(false);
  const injectionMessage = ref("");
  const lastInjectResult = ref<InjectResult | null>(null);

  // Computed
  const hasGamePath = computed(() => gamePath.value !== null && gamePath.value !== "");
  const isNetworkConnected = computed(
    () => networkStatus.value?.status === "connected"
  );
  const hasComponents = computed(() => components.value.length > 0);
  const githubConnected = computed(() => githubStatus.value?.reachable ?? false);

  // 勾选的组件实体（按 path 从 components 反查，保持勾选顺序无关）
  const selectedComponents = computed<ComponentItem[]>(() => {
    const byPath = new Map(components.value.map((c) => [c.path, c]));
    return selectedPaths.value
      .map((p) => byPath.get(p))
      .filter((c): c is ComponentItem => !!c);
  });

  // 当前目标版本的 loader（用于 UI 展示）
  const targetVersionOption = computed<GameVersionOption | undefined>(() =>
    GAME_VERSIONS.find((v) => v.version === targetVersion.value)
  );

  // Actions
  function initialize() {
    checkNetworkBackground();
  }

  // 加载游戏路径（注册表 DownloadPath）并同步到 store
  async function loadGamePath() {
    try {
      const result = await api.getGamePath();
      gamePath.value = result.path ?? null;
      if (!result.path) {
        error.value = result.error ?? "未找到游戏路径";
      }
      return gamePath.value;
    } catch (e) {
      gamePath.value = null;
      error.value = e instanceof Error ? e.message : "获取游戏路径失败";
      return null;
    }
  }

  // Background network check with error fallback
  async function checkNetworkBackground() {
    try {
      const status = await api.checkConnectionStatus();
      networkStatus.value = status;
      githubStatus.value = await api.checkWebsiteReachable("https://github.com");
    } catch (e) {
      console.error('Network check failed:', e);
      networkStatus.value = { status: 'disconnected' as const, message: '检测失败' };
      githubStatus.value = { reachable: false, error: '网络检测失败' };
    }
  }

  async function testGithubConnectivity() {
    try {
      githubStatus.value = await api.checkWebsiteReachable("https://github.com");
    } catch (e) {
      githubStatus.value = { reachable: false, error: "测试失败" };
    }
  }

  async function openExternalUrl(url: string) {
    try {
      await api.openUrl(url);
    } catch (e) {
      error.value = e instanceof Error ? e.message : "无法打开链接";
    }
  }

  async function scanComponents() {
    isLoading.value = true;
    try {
      components.value = await api.scanComponents();
      // 清理已不存在的勾选项
      const valid = new Set(components.value.map((c) => c.path));
      selectedPaths.value = selectedPaths.value.filter((p) => valid.has(p));
    } catch (e) {
      error.value = e instanceof Error ? e.message : "扫描组件失败";
    } finally {
      isLoading.value = false;
    }
  }

  // 勾选 / 取消勾选组件
  function toggleComponent(path: string) {
    const idx = selectedPaths.value.indexOf(path);
    if (idx >= 0) {
      selectedPaths.value.splice(idx, 1);
    } else {
      selectedPaths.value.push(path);
    }
  }

  function setTargetVersion(version: string) {
    targetVersion.value = version;
  }

  function clearSelection() {
    selectedPaths.value = [];
  }

  // 执行 cache 注入
  async function inject() {
    if (!gamePath.value) {
      error.value = "游戏路径无效，请先在首页确认网易我的世界安装目录";
      return null;
    }
    if (selectedComponents.value.length === 0) {
      error.value = "请至少勾选一个组件";
      return null;
    }

    isInjecting.value = true;
    injectionMessage.value = "正在写入 cache 覆盖目录...";
    error.value = null;
    lastInjectResult.value = null;

    try {
      const result = await api.injectComponents({
        downloadRoot: gamePath.value,
        version: targetVersion.value,
        components: selectedComponents.value.map((c) => ({
          kind: c.kind,
          path: c.path,
        })),
      });

      lastInjectResult.value = result;
      if (!result.success) {
        error.value = result.message;
        injectionMessage.value = "注入失败";
      } else {
        injectionMessage.value = result.message;
      }
      return result;
    } catch (e) {
      error.value = e instanceof Error ? e.message : "注入失败";
      injectionMessage.value = "注入失败";
      return null;
    } finally {
      isInjecting.value = false;
    }
  }

  function clearError() {
    error.value = null;
  }

  // Periodic network polling interval - use number for TS compatibility
  const networkPollingInterval = ref<number | null>(null);

  function startNetworkPolling() {
    if (networkPollingInterval.value) return;
    checkNetworkBackground();
    networkPollingInterval.value = setInterval(() => {
      checkNetworkBackground();
    }, 10000);
  }

  function stopNetworkPolling() {
    if (networkPollingInterval.value) {
      clearInterval(networkPollingInterval.value);
      networkPollingInterval.value = null;
    }
  }

  return {
    gamePath,
    networkStatus,
    githubStatus,
    components,
    selectedPaths,
    selectedComponents,
    targetVersion,
    targetVersionOption,
    isLoading,
    error,
    isInjecting,
    injectionMessage,
    lastInjectResult,
    hasGamePath,
    isNetworkConnected,
    hasComponents,
    githubConnected,
    initialize,
    loadGamePath,
    checkNetworkBackground,
    testGithubConnectivity,
    scanComponents,
    toggleComponent,
    setTargetVersion,
    clearSelection,
    inject,
    clearError,
    openExternalUrl,
    startNetworkPolling,
    stopNetworkPolling,
  };
});
