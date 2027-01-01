<script setup lang="ts">
import { useRouter, useRoute } from "vue-router";
import { useUiStore } from "../../stores/uiStore";

const router = useRouter();
const route = useRoute();
const ui = useUiStore();

interface NavItem {
  name: string;
  path: string;
  icon: string;
  label: string;
  group: string;
}

const navItems: NavItem[] = [
  { name: "home", path: "/", icon: "home", label: "首页", group: "main" },
  { name: "components", path: "/components", icon: "box", label: "组件管理", group: "main" },
  { name: "download", path: "/download", icon: "download", label: "模组下载", group: "main" },
  { name: "inject", path: "/inject", icon: "zap", label: "注入", group: "main" },
  { name: "settings", path: "/settings", icon: "sliders", label: "设置", group: "system" },
  { name: "about", path: "/about", icon: "info", label: "关于", group: "system" },
];

const groups = [
  { key: "main", label: "主功能" },
  { key: "system", label: "系统" },
];

function navigateTo(path: string) { router.push(path); }

function isActive(path: string): boolean {
  if (path === "/") return route.path === "/";
  return route.path.startsWith(path);
}

const iconMap: Record<string, string> = {
  // 首页（Lucide house）
  home: "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8 M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  // 组件管理（Lucide box 盒子）
  box: "M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z M3.3 7h17.4 M12 22V12",
  // 模组下载（Lucide download 下载）
  download: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M7 10l5 5 5-5 M12 15V3",
  // 注入（Lucide zap 闪电）
  zap: "M13 2 3 14h9l-1 8 10-12h-9l1-8z",
  // 设置（Lucide sliders-horizontal 水平滑块）
  sliders: "M21 4h-7 M10 4H3 M21 12h-9 M8 12H3 M21 20h-5 M12 20H3 M14 2v4 M8 10v4 M16 18v4",
  // 关于（Lucide info）
  info: "M12 16v-4 M12 8h.01 M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
  // 收起侧栏（Lucide chevrons-left 双箭头）
  chevrons: "M11 17l-5-5 5-5 M18 17l-5-5 5-5",
};
</script>

<template>
  <aside class="sidebar glass-strong" :class="{ collapsed: ui.sidebarCollapsed }">
    <div class="sidebar-logo" @click="navigateTo('/')">
      <div class="logo-icon">
        <svg width="28" height="28" viewBox="0 0 512 512" fill="none">
          <polygon points="256,286 424,202 424,262 256,346" fill="#4CD94C"/>
          <polygon points="256,346 424,262 424,358 256,442" fill="#B56A45"/>
          <polygon points="88,202 256,286 256,346 88,262" fill="#4CD94C"/>
          <polygon points="88,262 256,346 256,442 88,358" fill="#B56A45"/>
          <polygon points="256,118 424,202 256,286 88,202" fill="#4CD94C"/>
          <polygon points="256,118 424,202 424,358 256,442 88,358 88,202" fill="none" stroke="#141414" stroke-width="20" stroke-linejoin="round"/>
          <line x1="88" y1="202" x2="256" y2="286" stroke="#141414" stroke-width="14"/>
          <line x1="256" y1="286" x2="424" y2="202" stroke="#141414" stroke-width="14"/>
          <line x1="256" y1="286" x2="256" y2="442" stroke="#141414" stroke-width="14"/>
          <g transform="translate(256,340) scale(-7.8,7.8) translate(-12,-12)">
            <path fill="#FFFFFF" stroke="#141414" stroke-width="2" stroke-linejoin="round" d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/>
          </g>
        </svg>
      </div>
      <transition name="fade">
        <span v-if="!ui.sidebarCollapsed" class="logo-text">Ibuprofen Loader</span>
      </transition>
    </div>

    <nav class="sidebar-nav">
      <div v-for="group in groups" :key="group.key" class="nav-group">
        <transition name="fade">
          <div v-if="!ui.sidebarCollapsed" class="nav-group-label">{{ group.label }}</div>
        </transition>
        <div
          v-for="item in navItems.filter(i => i.group === group.key)"
          :key="item.name"
          class="nav-item"
          :class="{ active: isActive(item.path) }"
          @click="navigateTo(item.path)"
          :title="ui.sidebarCollapsed ? item.label : ''"
        >
          <svg class="nav-icon" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path :d="iconMap[item.icon] || iconMap.info" />
          </svg>
          <transition name="fade">
            <span v-if="!ui.sidebarCollapsed" class="nav-label">{{ item.label }}</span>
          </transition>
          <div v-if="isActive(item.path)" class="nav-active-indicator" />
        </div>
      </div>
    </nav>

    <div class="sidebar-footer">
      <div class="nav-item collapse-btn" @click="ui.toggleSidebar()">
        <svg class="nav-icon" :style="{ transform: ui.sidebarCollapsed ? 'rotate(180deg)' : '' }" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path :d="iconMap.chevrons" />
        </svg>
        <transition name="fade">
          <span v-if="!ui.sidebarCollapsed" class="nav-label">收起侧栏</span>
        </transition>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.sidebar { position: fixed; top: 0; left: 0; width: var(--sl-sidebar-width); height: 100vh; display: flex; flex-direction: column; z-index: 100; border-right: 1px solid var(--sl-border-light); transition: width var(--sl-transition-normal); overflow: hidden; }
.sidebar.collapsed { width: var(--sl-sidebar-collapsed-width); }
.sidebar-logo { display: flex; align-items: center; gap: var(--sl-space-sm); padding: var(--sl-space-md); height: 60px; cursor: pointer; flex-shrink: 0; }
.logo-icon { flex-shrink: 0; display: flex; align-items: center; justify-content: center; }
.logo-text { font-size: 1.125rem; font-weight: 700; white-space: nowrap; letter-spacing: -0.01em; }
.sidebar-nav { flex: 1; overflow-y: auto; overflow-x: hidden; padding: var(--sl-space-sm); }
.nav-group { margin-bottom: var(--sl-space-sm); }
.nav-group-label { padding: var(--sl-space-xs) var(--sl-space-sm); font-size: 0.6875rem; font-weight: 600; color: var(--sl-text-tertiary); text-transform: uppercase; letter-spacing: 0.05em; white-space: nowrap; }
.nav-item { display: flex; align-items: center; gap: var(--sl-space-sm); padding: 8px 12px; border-radius: var(--sl-radius-md); cursor: pointer; color: var(--sl-text-secondary); transition: all var(--sl-transition-fast); position: relative; white-space: nowrap; }
.nav-item:hover { background-color: var(--sl-primary-bg); color: var(--sl-primary); }
.nav-item.active { background-color: var(--sl-primary-bg); color: var(--sl-primary); font-weight: 500; }
.nav-active-indicator { position: absolute; right: 0; top: 50%; transform: translateY(-50%); width: 3px; height: 16px; background-color: var(--sl-primary); border-radius: var(--sl-radius-full); }
.nav-icon { flex-shrink: 0; transition: transform var(--sl-transition-normal); }
.nav-label { font-size: 0.875rem; white-space: nowrap; }
.sidebar-footer { flex-shrink: 0; padding: var(--sl-space-sm); border-top: 1px solid var(--sl-border-light); }
.fade-enter-active, .fade-leave-active { transition: opacity 0.15s ease; }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>
