<script setup lang="ts">
import { ref, computed } from "vue";
import { useAppStore } from "../stores/app";
import SLCard from "../components/common/SLCard.vue";
import SLButton from "../components/common/SLButton.vue";
import SLInput from "../components/common/SLInput.vue";
import SLSelect from "../components/common/SLSelect.vue";
import { GAME_VERSIONS } from "../types";
import type { McimSearchHit, McimVersion } from "../types";
import * as api from "../api/tauri";

const store = useAppStore();

const query = ref("");
const searching = ref(false);
const results = ref<McimSearchHit[]>([]);
const totalHits = ref(0);
const searched = ref(false);
const error = ref<string | null>(null);

// 展开的模组 slug 与其版本列表
const expandedSlug = ref<string | null>(null);
const versionsBySlug = ref<Record<string, McimVersion[]>>({});
const loadingVersions = ref(false);

// 下载状态
const downloading = ref<string | null>(null);
const downloadMsg = ref("");
const downloadOk = ref(false);

const versionOptions = GAME_VERSIONS.map((v) => ({
  label: `${v.version}（${v.loader === "neoforge" ? "NeoForge" : "Forge"}）`,
  value: v.version,
}));

const targetOption = computed(
  () => GAME_VERSIONS.find((v) => v.version === store.targetVersion) ?? GAME_VERSIONS[GAME_VERSIONS.length - 1]
);

const humanSize = (bytes: number) => {
  if (!bytes) return "未知";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + " " + sizes[i];
};

const humanDownloads = (n: number) => {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(1) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return String(n);
};

async function doSearch() {
  const q = query.value.trim();
  if (!q) return;
  searching.value = true;
  error.value = null;
  searched.value = true;
  downloadMsg.value = "";
  try {
    const res = await api.mcimSearch(q, 20);
    results.value = res.hits;
    totalHits.value = res.totalHits;
    expandedSlug.value = null;
  } catch (e) {
    error.value = e instanceof Error ? e.message : "搜索失败";
    results.value = [];
  } finally {
    searching.value = false;
  }
}

async function toggleVersions(hit: McimSearchHit) {
  if (expandedSlug.value === hit.slug) {
    expandedSlug.value = null;
    return;
  }
  expandedSlug.value = hit.slug;
  if (versionsBySlug.value[hit.slug]) return;

  loadingVersions.value = true;
  try {
    versionsBySlug.value[hit.slug] = await api.mcimVersions(hit.slug);
  } catch (e) {
    error.value = e instanceof Error ? e.message : "加载版本失败";
  } finally {
    loadingVersions.value = false;
  }
}

function primaryFile(v: McimVersion) {
  return v.files.find((f) => f.primary) ?? v.files[0];
}

async function downloadVersion(v: McimVersion) {
  const file = primaryFile(v);
  if (!file) {
    error.value = "该版本没有可下载的文件";
    return;
  }
  downloading.value = v.versionNumber;
  downloadOk.value = false;
  downloadMsg.value = "";
  try {
    await api.mcimDownload(file.url, file.filename, targetOption.value.cacheDir);
    downloadOk.value = true;
    downloadMsg.value = `已下载：${file.filename} → components/mods/${targetOption.value.cacheDir}/`;
    // 下载成功后刷新组件库，让新 mod 出现在组件管理中
    await store.scanComponents();
  } catch (e) {
    downloadOk.value = false;
    downloadMsg.value = e instanceof Error ? e.message : "下载失败";
  } finally {
    downloading.value = null;
  }
}
</script>

<template>
  <div class="download-view">
    <!-- 搜索区 -->
    <SLCard title="模组资源下载" subtitle="数据来源 Modrinth，优先官方源、失败自动切换 MCIM 镜像">
      <div class="search-row">
        <div class="version-select">
          <span class="field-label">目标版本</span>
          <SLSelect v-model="store.targetVersion" :options="versionOptions" />
        </div>
        <div class="search-box">
          <SLInput
            v-model="query"
            placeholder="搜索模组名称，如 sodium / optifine..."
            @keyup.enter="doSearch"
          />
        </div>
        <SLButton variant="primary" :loading="searching" @click="doSearch">搜索</SLButton>
      </div>
      <p class="hint">
        下载的文件会保存到组件库 <code>components/mods/{{ targetOption.cacheDir }}/</code>，
        随后可在「组件管理」中勾选注入。
      </p>
    </SLCard>

    <!-- 错误 -->
    <div v-if="error" class="error-banner">{{ error }}</div>

    <!-- 下载结果 -->
    <div v-if="downloadMsg" class="result-banner" :class="downloadOk ? 'ok' : 'fail'">
      {{ downloadMsg }}
    </div>

    <!-- 结果列表 -->
    <SLCard v-if="results.length > 0" :title="`搜索结果（${totalHits}）`">
      <div class="result-list">
        <div v-for="hit in results" :key="hit.slug" class="result-item">
          <div class="hit-row" @click="toggleVersions(hit)">
            <img v-if="hit.iconUrl" :src="hit.iconUrl" class="hit-icon" alt="" loading="lazy" />
            <div v-else class="hit-icon placeholder">M</div>
            <div class="hit-body">
              <div class="hit-title">{{ hit.title }}</div>
              <div class="hit-meta">
                <span class="hit-author">{{ hit.author || "未知作者" }}</span>
                <span class="dot">·</span>
                <span>{{ humanDownloads(hit.downloads) }} 下载</span>
              </div>
              <div class="hit-desc">{{ hit.description }}</div>
            </div>
            <svg class="hit-arrow" :class="{ open: expandedSlug === hit.slug }" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M6 9l6 6 6-6" />
            </svg>
          </div>

          <!-- 版本列表 -->
          <div v-if="expandedSlug === hit.slug" class="version-panel">
            <div v-if="loadingVersions" class="panel-tip">加载版本中...</div>
            <div v-else-if="!versionsBySlug[hit.slug]" class="panel-tip">加载失败</div>
            <div v-else-if="versionsBySlug[hit.slug].length === 0" class="panel-tip">暂无版本</div>
            <div v-else class="version-list">
              <div v-for="v in versionsBySlug[hit.slug]" :key="v.id" class="version-row">
                <div class="version-info">
                  <div class="version-name">{{ v.versionNumber }}</div>
                  <div class="version-tags">
                    <span
                      v-for="loader in v.loaders"
                      :key="loader"
                      class="badge"
                      :class="'loader-' + loader"
                    >{{ loader }}</span>
                    <span class="version-games">{{ v.gameVersions.slice(0, 4).join(" / ") }}</span>
                  </div>
                </div>
                <div class="version-actions">
                  <span class="version-size">{{ humanSize(primaryFile(v)?.size ?? 0) }}</span>
                  <SLButton
                    variant="primary"
                    size="sm"
                    :loading="downloading === v.versionNumber"
                    @click.stop="downloadVersion(v)"
                  >
                    下载
                  </SLButton>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </SLCard>

    <!-- 空态 -->
    <div v-else-if="searched && !searching" class="empty-state">
      <svg width="80" height="80" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
        <circle cx="11" cy="11" r="8" />
        <path d="m21 21-4.35-4.35" />
      </svg>
      <h3>没有找到相关模组</h3>
      <p>换个关键词试试，或检查网络连接后重试</p>
    </div>
  </div>
</template>

<style scoped>
.download-view {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-lg);
  padding-bottom: var(--sl-space-xl);
}

.search-row {
  display: flex;
  align-items: flex-end;
  gap: var(--sl-space-md);
  flex-wrap: wrap;
}

.version-select {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-xs);
  min-width: 200px;
}

.field-label {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--sl-text-secondary);
}

.search-box {
  flex: 1;
  min-width: 240px;
}

.hint {
  margin: var(--sl-space-md) 0 0;
  font-size: 0.8125rem;
  color: var(--sl-text-tertiary);
}

.hint code {
  font-family: var(--sl-font-mono);
  color: var(--sl-primary);
}

.error-banner {
  padding: var(--sl-space-md) var(--sl-space-lg);
  background: rgba(239, 68, 68, 0.1);
  color: #ef4444;
  border: 1px solid #ef4444;
  border-radius: var(--sl-radius-md);
  font-size: 0.875rem;
}

.result-banner {
  padding: var(--sl-space-md) var(--sl-space-lg);
  border-radius: var(--sl-radius-md);
  font-size: 0.875rem;
  border: 1px solid;
}

.result-banner.ok {
  background: rgba(34, 197, 94, 0.1);
  color: #22c55e;
  border-color: #22c55e;
}

.result-banner.fail {
  background: rgba(239, 68, 68, 0.1);
  color: #ef4444;
  border-color: #ef4444;
}

.result-list {
  display: flex;
  flex-direction: column;
  gap: var(--sl-space-sm);
}

.result-item {
  border: 1px solid var(--sl-border-light);
  border-radius: var(--sl-radius-md);
  overflow: hidden;
  background: var(--sl-surface);
}

.hit-row {
  display: flex;
  align-items: center;
  gap: var(--sl-space-md);
  padding: var(--sl-space-md);
  cursor: pointer;
  transition: background 0.15s ease;
}

.hit-row:hover {
  background: var(--sl-primary-bg);
}

.hit-icon {
  width: 44px;
  height: 44px;
  border-radius: var(--sl-radius-sm);
  object-fit: cover;
  flex-shrink: 0;
  background: #f3f4f6;
}

.hit-icon.placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  color: var(--sl-primary);
}

.hit-body {
  flex: 1;
  min-width: 0;
}

.hit-title {
  font-weight: 600;
  font-size: 1rem;
  color: var(--sl-text-primary);
}

.hit-meta {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.75rem;
  color: var(--sl-text-tertiary);
  margin-top: 2px;
}

.hit-author {
  color: var(--sl-text-secondary);
}

.dot {
  opacity: 0.6;
}

.hit-desc {
  font-size: 0.8125rem;
  color: var(--sl-text-secondary);
  margin-top: 4px;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.hit-arrow {
  flex-shrink: 0;
  color: var(--sl-text-tertiary);
  transition: transform 0.15s ease;
}

.hit-arrow.open {
  transform: rotate(180deg);
}

.version-panel {
  border-top: 1px solid var(--sl-border-light);
  padding: var(--sl-space-sm) var(--sl-space-md);
  background: var(--sl-bg);
}

.panel-tip {
  padding: var(--sl-space-md);
  text-align: center;
  color: var(--sl-text-tertiary);
  font-size: 0.875rem;
}

.version-list {
  display: flex;
  flex-direction: column;
}

.version-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sl-space-md);
  padding: var(--sl-space-sm) 0;
  border-bottom: 1px dashed var(--sl-border-light);
}

.version-row:last-child {
  border-bottom: none;
}

.version-info {
  min-width: 0;
}

.version-name {
  font-weight: 600;
  font-size: 0.875rem;
  color: var(--sl-text-primary);
}

.version-tags {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 4px;
  flex-wrap: wrap;
}

.badge {
  font-size: 0.7rem;
  padding: 1px 8px;
  border-radius: var(--sl-radius-full);
  font-weight: 500;
  text-transform: lowercase;
}

.loader-forge {
  background: rgba(245, 158, 11, 0.15);
  color: #f59e0b;
}

.loader-neoforge {
  background: rgba(34, 197, 94, 0.15);
  color: #22c55e;
}

.loader-fabric {
  background: rgba(96, 165, 250, 0.15);
  color: #60a5fa;
}

.loader-quilt {
  background: rgba(168, 85, 247, 0.15);
  color: #a855f7;
}

.version-games {
  font-size: 0.7rem;
  color: var(--sl-text-tertiary);
}

.version-actions {
  display: flex;
  align-items: center;
  gap: var(--sl-space-sm);
  flex-shrink: 0;
}

.version-size {
  font-family: var(--sl-font-mono);
  font-size: 0.75rem;
  color: var(--sl-text-tertiary);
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
</style>
