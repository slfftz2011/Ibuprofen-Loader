<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "../stores/app";
import SLCard from "../components/common/SLCard.vue";
import SLButton from "../components/common/SLButton.vue";
import SLBadge from "../components/common/SLBadge.vue";
import SLProgress from "../components/common/SLProgress.vue";
import type { GamePathResult } from "../types";

const router = useRouter();
const store = useAppStore();

const gamePathStatus = computed<GamePathResult | null>(() => {
  if (store.gamePath) return { path: store.gamePath };
  if (store.error) return { error: store.error };
  return null;
});
const isInitializing = ref(true);
const actionError = ref<string | null>(null);

onMounted(async () => {
  await initializeDashboard();
  store.startNetworkPolling();
  isInitializing.value = false;
});

async function initializeDashboard() {
  try {
    await store.loadGamePath();
    await store.scanComponents();
  } catch (e) {
    actionError.value = "初始化失败: " + (e as Error).message;
  }
}

function getPathStatusVariant(): "success" | "warning" | "error" {
  if (!gamePathStatus.value) return "warning";
  if (gamePathStatus.value.path) return "success";
  if (gamePathStatus.value.error) return "error";
  return "warning";
}

function getNetworkVariant(): "success" | "warning" | "error" {
  if (!store.networkStatus) return "warning";
  switch (store.networkStatus.status) {
    case "connected": return "success";
    case "limited": return "warning";
    case "disconnected": return "error";
    default: return "warning";
  }
}
</script>

<template>
  <div class="home-view animate-fade-in-up">
    <!-- Error Banner -->
    <div v-if="actionError" class="error-banner">
      <span>{{ actionError }}</span>
      <button class="error-close" @click="actionError = null">×</button>
    </div>

    <!-- Loader Status Grid -->
    <div class="status-grid">
      <!-- Game Path Status -->
      <SLCard title="游戏路径" class="status-card">
        <div class="status-main">
          <SLBadge 
            :text="gamePathStatus?.path ? '已找到' : '未找到'" 
            :variant="getPathStatusVariant()"
            size="lg"
          />
          <div class="status-path" v-if="gamePathStatus?.path">
            {{ gamePathStatus.path }}
          </div>
          <div class="status-error" v-else-if="gamePathStatus?.error">
            {{ gamePathStatus.error }}
          </div>
        </div>
        <SLButton 
          variant="ghost" 
          size="sm" 
          @click="initializeDashboard"
          :disabled="isInitializing"
        >
          刷新
        </SLButton>
      </SLCard>

      <!-- Network Status -->
      <SLCard title="网络状态" class="status-card">
        <div class="status-main">
          <SLBadge 
            :text="store.networkStatus?.status === 'connected' ? '已连接' : store.networkStatus?.message || '检测中...'" 
            :variant="getNetworkVariant()"
            size="lg"
          />
          <div class="status-detail">
            GitHub: <SLBadge 
              :text="store.githubConnected ? '✓ 可达' : '✗ 不可达'" 
              :variant="store.githubConnected ? 'success' : 'error'"
              size="sm"
            />
          </div>
        </div>
      </SLCard>

      <!-- Components Status -->
      <SLCard title="组件库" class="status-card">
        <div class="status-main">
          <div class="components-count">
            {{ store.components.length }} 个组件
          </div>
          <SLProgress :value="Math.min(store.components.length * 5, 100)" />
        </div>
        <SLButton 
          variant="primary" 
          @click="router.push('/components')"
          :disabled="!store.hasGamePath"
        >
          管理组件
        </SLButton>
      </SLCard>

      <!-- Quick Actions -->
      <SLCard title="快速操作">
        <div class="quick-actions">
          <SLButton 
            variant="primary" 
            size="lg" 
            @click="router.push('/components')"
            :disabled="!store.hasGamePath"
          >
            组件注入
          </SLButton>
          <SLButton variant="secondary" size="lg" @click="router.push('/settings')">
            设置
          </SLButton>
        </div>
      </SLCard>
    </div>

    <!-- Recent Activity / Tips -->
    <SLCard title="准备工作">
      <div class="tips-grid">
        <div class="tip-item">
          <div class="tip-icon">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>
            </svg>
          </div>
          <div>
            <h4>组件目录</h4>
            <p>组件库按「类型/版本目录」组织（如 mods/V_1_21_11），放入后点击“管理组件”扫描</p>
          </div>
        </div>
        <div class="tip-item">
          <div class="tip-icon">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M6 11h4 M8 9v4 M15 12h.01 M18 10h.01 M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z"/>
            </svg>
          </div>
          <div>
            <h4>启动游戏</h4>
            <p>勾选组件并注入后启动网易我的世界，启动器自动覆盖注入</p>
          </div>
        </div>
        <div class="tip-item">
          <div class="tip-icon">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8 M21 3v5h-5 M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16 M3 21v-5h5"/>
            </svg>
          </div>
          <div>
            <h4>Cache 注入</h4>
            <p>写入 cache 覆盖目录，无需卡 timing 复制文件夹</p>
          </div>
        </div>
      </div>
    </SLCard>

    <!-- Loading Overlay -->
    <div v-if="isInitializing" class="loading-overlay">
      <div class="spinner-lg"></div>
      <span>初始化仪表盘...</span>
    </div>
  </div>
</template>

<style scoped>
.home-view {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-lg);
  padding-bottom: var(--sl-space-xl);
}

.error-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--sl-space-sm) var(--sl-space-md);
  background: rgba(var(--sl-error-rgb), 0.1);
  border: 1px solid rgba(var(--sl-error-rgb), 0.2);
  border-radius: var(--sl-radius-md);
  color: var(--sl-error);
  font-size: 0.875rem;
  backdrop-filter: blur(10px);
}

.status-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: var(--sl-space-md);
}

.status-card {
  display: flex;
  flex-direction: column;
}

.status-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-sm);
  margin-bottom: var(--sl-space-md);
}

.status-path {
  font-family: var(--sl-font-mono);
  font-size: 0.875rem;
  color: var(--sl-text-secondary);
  word-break: break-all;
  padding: var(--sl-space-xs) var(--sl-space-sm);
  background: rgba(255,255,255,0.05);
  border-radius: var(--sl-radius-sm);
}

.status-error {
  color: var(--sl-error);
  font-size: 0.875rem;
}

.components-count {
  font-size: 1.5rem;
  font-weight: 600;
  color: var(--sl-primary);
}

.quick-actions {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-md);
}

.tips-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: var(--sl-space-lg);
}

.tip-item {
  display: flex;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md);
  border: 1px solid var(--sl-border-light);
  border-radius: var(--sl-radius-md);
  transition: all 0.2s ease;
}

.tip-item:hover {
  border-color: var(--sl-primary);
  background: rgba(var(--sl-primary-rgb), 0.05);
}

.tip-icon {
  width: 48px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--sl-radius-md);
  background: var(--sl-primary-bg);
  color: var(--sl-primary);
  flex-shrink: 0;
}

.tip-item h4 {
  margin: 0 0 var(--sl-space-xs) 0;
  font-size: 0.9375rem;
  font-weight: 600;
}

.tip-item p {
  margin: 0;
  color: var(--sl-text-secondary);
  font-size: 0.875rem;
  line-height: 1.5;
}

.loading-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0,0,0,0.5);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  backdrop-filter: blur(4px);
}

.spinner-lg {
  width: 48px;
  height: 48px;
  border: 4px solid var(--sl-border);
  border-top-color: var(--sl-primary);
  border-radius: 50%;
  animation: sl-spin 1s linear infinite;
  margin-bottom: var(--sl-space-sm);
}

@media (max-width: 768px) {
  .status-grid {
    grid-template-columns: 1fr;
  }
  
  .tips-grid {
    grid-template-columns: 1fr;
  }
}
</style>

