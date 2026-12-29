<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "../stores/app";
import SLCard from "../components/common/SLCard.vue";
import SLButton from "../components/common/SLButton.vue";
import SLInput from "../components/common/SLInput.vue";
import type { ComponentItem } from "../types";

const router = useRouter();
const store = useAppStore();

const searchQuery = ref("");

const KIND_LABEL: Record<string, string> = {
  mods: "模组",
  config: "配置",
  resourcepacks: "资源包",
};

const KIND_ORDER = ["mods", "config", "resourcepacks"];

const filtered = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return store.components;
  return store.components.filter(
    (c) =>
      c.version.toLowerCase().includes(q) ||
      c.kind.toLowerCase().includes(q) ||
      c.loader.toLowerCase().includes(q)
  );
});

// 按类型分组，保持 mods/config/resourcepacks 顺序
const grouped = computed(() => {
  const map = new Map<string, ComponentItem[]>();
  for (const c of filtered.value) {
    if (!map.has(c.kind)) map.set(c.kind, []);
    map.get(c.kind)!.push(c);
  }
  return KIND_ORDER.filter((k) => map.has(k)).map((k) => ({
    kind: k,
    label: KIND_LABEL[k] ?? k,
    items: map.get(k)!,
  }));
});

const isSelected = (path: string) => store.selectedPaths.includes(path);

const humanSize = (bytes: number) => {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
};

onMounted(() => {
  if (store.components.length === 0) {
    store.scanComponents();
  }
});
</script>

<template>
  <div class="components-view">
    <!-- Header -->
    <div class="header-row">
      <SLInput
        v-model="searchQuery"
        placeholder="搜索版本 / 类型 / 加载器..."
        class="search-input"
      />
      <div class="stats">
        <span>{{ store.selectedPaths.length }} 个已选 / {{ store.components.length }} 个组件</span>
        <SLButton @click="store.scanComponents()" variant="ghost" :loading="store.isLoading">
          刷新
        </SLButton>
      </div>
    </div>

    <!-- Empty state -->
    <div v-if="store.components.length === 0" class="empty-state">
      <svg width="80" height="80" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
        <polyline points="17 8 12 13 7 8"/>
        <path d="M7 20v-5a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v5"/>
        <line x1="7" y1="3" x2="17" y2="3"/>
        <line x1="12" y1="12" x2="12" y2="20"/>
      </svg>
      <h3>还没有组件</h3>
      <p>组件库按「类型 / 版本目录」组织，例如：</p>
      <code class="dir-hint">
        components/mods/V_1_21_11/<br/>
        components/config/V_1_20/<br/>
        components/resourcepacks/V_1_21_11/
      </code>
      <p>放入文件后点击「刷新」扫描</p>
      <SLButton @click="store.scanComponents()" variant="primary">
        刷新扫描
      </SLButton>
    </div>

    <!-- Grouped component list -->
    <div v-else class="groups">
      <SLCard
        v-for="group in grouped"
        :key="group.kind"
        :title="group.label"
        :subtitle="`${group.items.length} 个版本目录`"
      >
        <div class="item-list">
          <label
            v-for="item in group.items"
            :key="item.path"
            class="item-row"
            :class="{ selected: isSelected(item.path) }"
          >
            <input
              type="checkbox"
              class="item-check"
              :checked="isSelected(item.path)"
              @change="store.toggleComponent(item.path)"
            />
            <div class="item-body">
              <div class="item-title">
                <span class="item-version">{{ item.version }}</span>
                <span class="badge" :class="'loader-' + item.loader">
                  {{ item.loader }}
                </span>
              </div>
              <div class="item-meta">
                {{ item.cacheDir }} · {{ item.fileCount }} 个文件 · {{ humanSize(item.size) }}
              </div>
            </div>
          </label>
        </div>
      </SLCard>
    </div>

    <!-- Sticky action bar -->
    <div v-if="store.components.length > 0" class="action-bar">
      <div class="action-info">
        <span v-if="store.selectedPaths.length > 0">
          已选 {{ store.selectedPaths.length }} 个组件
        </span>
        <span v-else>请勾选要注入的组件</span>
      </div>
      <div class="action-buttons">
        <SLButton variant="ghost" @click="store.clearSelection()">
          清空选择
        </SLButton>
        <SLButton
          variant="primary"
          size="lg"
          :disabled="store.selectedPaths.length === 0"
          @click="router.push('/inject')"
        >
          去注入 →
        </SLButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.components-view {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-lg);
  padding-bottom: var(--sl-space-xl);
}

.header-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: var(--sl-space-md);
}

.search-input {
  flex: 1;
  max-width: 400px;
}

.stats {
  display: flex;
  align-items: center;
  gap: var(--sl-space-md);
  color: var(--sl-text-secondary);
  font-size: 0.875rem;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: var(--sl-space-3xl);
  gap: var(--sl-space-md);
  color: var(--sl-text-tertiary);
  text-align: center;
}

.empty-state svg {
  color: var(--sl-text-tertiary);
}

.empty-state h3 {
  margin: 0;
  font-size: 1.25rem;
  font-weight: 600;
  color: var(--sl-text-primary);
}

.empty-state p {
  margin: 0;
  opacity: 0.8;
}

.dir-hint {
  font-family: var(--sl-font-mono);
  font-size: 0.8125rem;
  line-height: 1.6;
  padding: var(--sl-space-md);
  background: var(--sl-surface);
  border: 1px solid var(--sl-border-light);
  border-radius: var(--sl-radius-md);
  color: var(--sl-primary);
}

.groups {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-lg);
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-sm);
}

.item-row {
  display: flex;
  align-items: center;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md);
  border: 1px solid var(--sl-border-light);
  border-radius: var(--sl-radius-md);
  cursor: pointer;
  transition: all 0.15s ease;
  background: var(--sl-surface);
}

.item-row:hover {
  border-color: var(--sl-primary);
}

.item-row.selected {
  border-color: var(--sl-primary);
  background: var(--sl-primary-bg);
}

.item-check {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  cursor: pointer;
  accent-color: var(--sl-primary);
}

.item-body {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.item-title {
  display: flex;
  align-items: center;
  gap: var(--sl-space-sm);
}

.item-version {
  font-weight: 600;
  font-size: 1rem;
  color: var(--sl-text-primary);
}

.badge {
  font-size: 0.75rem;
  padding: 2px 8px;
  border-radius: var(--sl-radius-full);
  font-weight: 500;
  text-transform: uppercase;
}

.loader-forge {
  background: rgba(245, 158, 11, 0.15);
  color: var(--sl-warning);
}

.loader-neoforge {
  background: rgba(34, 197, 94, 0.15);
  color: var(--sl-success);
}

.item-meta {
  font-family: var(--sl-font-mono);
  font-size: 0.75rem;
  color: var(--sl-text-tertiary);
}

.action-bar {
  position: sticky;
  bottom: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md) var(--sl-space-lg);
  background: var(--sl-bg);
  border: 1px solid var(--sl-border);
  border-radius: var(--sl-radius-lg);
  box-shadow: 0 -4px 24px rgba(0, 0, 0, 0.06);
}

.action-info {
  color: var(--sl-text-secondary);
  font-size: 0.875rem;
}

.action-buttons {
  display: flex;
  gap: var(--sl-space-sm);
}

@media (max-width: 768px) {
  .header-row {
    flex-direction: column;
    align-items: stretch;
  }

  .action-bar {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>
