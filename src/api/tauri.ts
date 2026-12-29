import { invoke } from "@tauri-apps/api/core";
import type { ComponentItem, GamePathResult, ConnectionStatus, WebsiteCheckResult, InjectRequest, InjectResult } from "../types";

// Core invoke helper
async function tauriInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return await invoke<T>(command, { ...args });
}

// Registry
export async function getGamePath(): Promise<GamePathResult> {
  return tauriInvoke('get_netease_download_path');
}

// Network
export async function checkConnectionStatus(): Promise<ConnectionStatus> {
  return tauriInvoke('check_connection_status');
}

export async function checkWebsiteReachable(url: string): Promise<WebsiteCheckResult> {
  return tauriInvoke('check_website_reachable', { url });
}

// File Processor
export async function scanComponents(): Promise<ComponentItem[]> {
  return tauriInvoke('scan_components');
}

export async function checkComponentsDir(): Promise<boolean> {
  return tauriInvoke('check_or_create_components_dir');
}

// Injection
export async function injectComponents(request: InjectRequest): Promise<InjectResult> {
  return tauriInvoke('inject_components', { request });
}

// URL
export async function openUrl(url: string): Promise<void> {
  return tauriInvoke('open_url', { url });
}

// System
export async function getAppVersion(): Promise<string> {
  return tauriInvoke('get_app_version');
}
