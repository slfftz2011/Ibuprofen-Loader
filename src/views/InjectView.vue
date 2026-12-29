<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "../stores/app";
import SLCard from "../components/common/SLCard.vue";
import SLButton from "../components/common/SLButton.vue";
import SLSelect from "../components/common/SLSelect.vue";
import { GAME_VERSIONS } from "../types";

const router = useRouter();
const store = useAppStore();

const versionOptions = GAME_VERSIONS.map((v) => ({
  label: `${v.version}（${v.loader === "neoforge" ? "NeoForge" : "Forge"}）`,
  value: v.version,
}));

const KIND_LABEL: Record<string, string> = {
  mods: "模组",
  config: "配置",
  resourcepacks: "资源包",
};

const canInject = computed(
  () =>
    store.hasGamePath &&
    store.selectedComponents.length > 0 &&
    !store.isInjecting
);

onMounted(() => {
  // 确保游戏路径已加载；未勾选组件则引导回组件管理
  if (!store.gamePath) {
    store.loadGamePath();
  }
  if (store.selectedComponents.length === 0 && store.components.length === 0) {
    store.scanComponents();
  }
});

async function startInject() {
  if (!canInject.value) return;
  await store.inject();
}
</script>

<template>
  <div class="inject-view">
    <SLCard title="组件注入" subtitle="写入 cache 覆盖目录，启动器进入对应版本时自动注入">
      <!-- Target version -->
      <div class="section">
        <label class="section-label">目标游戏版本</label>
        <SLSelect
          v-model="store.targetVersion"
          :options="versionOptions"
          class="version-select"
        />
        <p class="section-hint">
          cache 目录：cache\game\{{ store.targetVersionOption?.cacheDir }}（{{ store.targetVersionOption?.loader }}）
        </p>
      </div>

      <!-- Selected components -->
      <div class="section">
        <label class="section-label">已勾选组件（{{ store.selectedComponents.length }}）</label>

        <div v-if="store.selectedComponents.length === 0" class="empty-selection">
          <p>尚未勾选组件。</p>
          <SLButton variant="secondary" @click="router.push('/components')">
            去组件管理勾选
          </SLButton>
        </div>

        <div v-else class="selected-list">
          <div
            v-for="item in store.selectedComponents"
            :key="item.path"
            class="selected-row"
          >
            <div class="selected-info">
              <span class="selected-kind">{{ KIND_LABEL[item.kind] ?? item.kind }}</span>
              <span class="selected-version">{{ item.version }}</span>
              <span class="selected-loader">{{ item.loader }}</span>
            </div>
            <button
              class="remove-btn"
              title="取消勾选"
              @click="store.toggleComponent(item.path)"
            >
              ×
            </button>
          </div>
        </div>
      </div>

      <!-- Inject action -->
      <div class="section action-section">
        <SLButton
          variant="primary"
          size="lg"
          :disabled="!canInject"
          :loading="store.isInjecting"
          class="inject-btn"
          @click="startInject"
        >
          {{ store.isInjecting ? "正在注入..." : "开始注入" }}
        </SLButton>

        <div v-if="!store.hasGamePath" class="warn-hint">
          未检测到游戏路径，请先在首页确认网易我的世界安装目录。
        </div>
        <div v-else-if="store.selectedComponents.length === 0" class="warn-hint">
          请先勾选要注入的组件。
        </div>
      </div>

      <!-- Result -->
      <div v-if="store.lastInjectResult" class="result-panel" :class="store.lastInjectResult.success ? 'ok' : 'err'">
        <p class="result-msg">{{ store.lastInjectResult.message }}</p>
        <div v-if="store.lastInjectResult.success" class="result-meta">
          <span>版本：{{ store.lastInjectResult.targetVersion }}</span>
          <span>加载器：{{ store.lastInjectResult.loader }}</span>
          <span>写入文件：{{ store.lastInjectResult.copiedFiles }} 个</span>
          <span v-if="store.lastInjectResult.removedOfficialMods > 0">
            删除官方 mod：{{ store.lastInjectResult.removedOfficialMods }} 个
          </span>
          <span v-if="store.lastInjectResult.neteaseMod">
            已替换联机 mod：{{ store.lastInjectResult.neteaseMod }}
          </span>
        </div>
      </div>

      <div v-else-if="store.error" class="result-panel err">
        <p class="result-msg">{{ store.error }}</p>
      </div>

      <!-- Steps preview -->
      <div class="steps-preview">
        <h4>注入流程</h4>
        <div class="steps-list">
          <div class="step">
            <div class="step-number">1</div>
            <span>勾选组件并选择目标游戏版本</span>
          </div>
          <div class="step">
            <div class="step-number">2</div>
            <span>写入 cache\game\{{ store.targetVersionOption?.cacheDir }}\ 对应子目录</span>
          </div>
          <div class="step">
            <div class="step-number">3</div>
            <span>写入第三方联机 mod 并删除官方强装 mod（@0）</span>
          </div>
          <div class="step">
            <div class="step-number">4</div>
            <span>启动游戏，启动器自动覆盖注入，无需卡 timing</span>
          </div>
        </div>
      </div>
    </SLCard>
  </div>
</template>

<style scoped>
.inject-view {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-2xl);
  max-width: 800px;
}

.section {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md) 0;
  border-bottom: 1px solid var(--sl-border-light);
}

.section:last-of-type {
  border-bottom: none;
}

.section-label {
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--sl-text-primary);
}

.section-hint {
  margin: 0;
  font-family: var(--sl-font-mono);
  font-size: 0.8125rem;
  color: var(--sl-text-tertiary);
}

.version-select {
  max-width: 320px;
}

.empty-selection {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--sl-space-md);
  color: var(--sl-text-tertiary);
}

.empty-selection p {
  margin: 0;
}

.selected-list {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-sm);
}

.selected-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--sl-space-sm) var(--sl-space-md);
  background: var(--sl-surface);
  border: 1px solid var(--sl-border-light);
  border-radius: var(--sl-radius-md);
}

.selected-info {
  display: flex;
  align-items: center;
  gap: var(--sl-space-sm);
}

.selected-kind {
  font-weight: 600;
  color: var(--sl-primary);
}

.selected-version {
  font-family: var(--sl-font-mono);
  font-size: 0.875rem;
}

.selected-loader {
  font-size: 0.75rem;
  color: var(--sl-text-tertiary);
  text-transform: uppercase;
}

.remove-btn {
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: none;
  border-radius: var(--sl-radius-sm);
  background: transparent;
  color: var(--sl-text-tertiary);
  font-size: 1.25rem;
  cursor: pointer;
  transition: all 0.15s ease;
}

.remove-btn:hover {
  background: rgba(239, 68, 68, 0.12);
  color: var(--sl-error);
}

.action-section {
  align-items: center;
}

.inject-btn {
  width: 280px;
  height: 56px;
}

.warn-hint {
  font-size: 0.8125rem;
  color: var(--sl-warning);
  text-align: center;
}

.result-panel {
  padding: var(--sl-space-md) var(--sl-space-lg);
  border-radius: var(--sl-radius-md);
  font-size: 0.875rem;
}

.result-panel.ok {
  background: rgba(34, 197, 94, 0.1);
  border: 1px solid rgba(34, 197, 94, 0.25);
  color: var(--sl-success);
}

.result-panel.err {
  background: rgba(239, 68, 68, 0.1);
  border: 1px solid rgba(239, 68, 68, 0.25);
  color: var(--sl-error);
}

.result-msg {
  margin: 0 0 var(--sl-space-xs) 0;
  font-weight: 600;
}

.result-meta {
  display: flex;
  flex-wrap: wrap;
  gap: var(--sl-space-md);
  font-size: 0.8125rem;
  opacity: 0.9;
}

.steps-preview {
  opacity: 0.85;
}

.steps-preview h4 {
  margin-bottom: var(--sl-space-md);
  color: var(--sl-text-primary);
}

.steps-list {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-md);
}

.step {
  display: flex;
  align-items: center;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md);
  background: rgba(255, 255, 255, 0.03);
  border-radius: var(--sl-radius-md);
  border-left: 4px solid var(--sl-primary);
  font-size: 0.875rem;
}

.step-number {
  width: 28px;
  height: 28px;
  background: var(--sl-primary);
  color: white;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 600;
  font-size: 0.8125rem;
  flex-shrink: 0;
}
</style>
