<template>
  <section class="reels-view" :class="{ 'reels-view--home-overlay': isHomeOverlay, 'reels-view--rail-hidden': appStore.reelsRailHidden }">
    <div
      v-if="activeItem?.thumbnailUrl"
      class="reels-view__ambient"
      aria-hidden="true"
      data-test="reels-ambient"
    >
      <div
        v-for="(layer, index) in ambientLayers"
        :key="index"
        class="reels-view__ambient-media"
        :class="{ 'reels-view__ambient-media--visible': ambientVisibleLayer === index }"
        :style="layer"
      />
      <div class="reels-view__ambient-shade" />
    </div>
    <button v-if="isHomeOverlay" class="reels-view__close" type="button" :aria-label="t('common.close')" @click="closeViewer">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4L20 20M20 4L4 20" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" /></svg>
    </button>
    <section v-if="appStore.isLibraryUnavailable" class="reels-view__message-card">
      <p class="reels-view__eyebrow">{{ t('nav.reels') }}</p>
      <h1 class="reels-view__title">{{ t('reels.view.libraryUnavailableTitle') }}</h1>
      <p class="reels-view__message">{{ appStore.libraryUnavailableReason }}</p>
    </section>

    <section v-else-if="reelsStore.error" class="reels-view__message-card">
      <p class="reels-view__eyebrow">{{ t('nav.reels') }}</p>
      <h1 class="reels-view__title">{{ t('reels.view.loadErrorTitle') }}</h1>
      <p class="reels-view__message">{{ reelsStore.error }}</p>
    </section>


    <section v-else-if="reelsStore.initialized && reelsStore.items.length === 0" class="reels-view__message-card">
      <p class="reels-view__eyebrow">{{ t('nav.reels') }}</p>
      <h1 class="reels-view__title">{{ t('reels.view.emptyTitle') }}</h1>
      <p class="reels-view__message">{{ t('reels.view.emptyDescription') }}</p>
    </section>

    <div
      v-else
      class="reels-view__layout"
      :class="{
        'reels-view__layout--active-portrait': activeItem && activeItem.height > activeItem.width,
        'reels-view__layout--active-landscape': isLandscapeFill
      }"
      :style="{ '--reels-active-stage-ratio': activeItem && activeItem.width > 0 && activeItem.height > 0 ? activeItem.width / activeItem.height : 9 / 16 }"
    >
      <div class="reels-view__deck-shell">
        <ReelDeck
          ref="deckElement"
          :items="reelsStore.items"
          :folders="knownFolders"
          :active-reel-id="reelsStore.activeReelId"
          :loading="reelsStore.loading"
          :external-metadata="showExternalMetadata"
          @active-change="handleActiveChange"
          @preview-change="handlePreviewChange"
          @prefetch="handlePrefetch"
        >
          <template #mobile-action-rail="{ item }">
            <ReelActionRail
              v-if="isMobileViewport"
              class="reels-view__action-rail reels-view__action-rail--mobile"
              :item="item"
              :info-open="isInfoSidebarOpen"
              @toggle-info="handleInfoToggle"
            >
              <template #info-panel>
                <Transition name="reels-info-popup">
                  <div v-if="isInfoSidebarOpen" data-test="info-shell" class="reels-view__info-shell">
                    <ReelInfoSidebar
                      :item="item"
                      :folder="activeFolder"
                      anchor="right"
                      :open="isInfoSidebarOpen"
                      @close="closeInfoSidebar"
                    />
                  </div>
                </Transition>
              </template>
            </ReelActionRail>
          </template>
        </ReelDeck>
        <div
          v-if="!isMobileViewport && !isHomeOverlay"
          class="reels-view__rail-toggle"
          :class="{ 'reels-view__rail-toggle--suppressed': railHintSuppressed }"
          @mouseenter="onRailEnter"
          @mouseleave="onRailLeave"
        >
          <button
            class="reels-view__rail-button"
            type="button"
            :aria-label="t(appStore.reelsRailHidden ? 'reels.view.showRail' : 'reels.view.hideRail')"
            @click="toggleRail"
          >
            <span
              class="reels-view__rail-icon"
              :class="appStore.reelsRailHidden ? 'i-fluent-chevron-right-20-regular' : 'i-fluent-chevron-left-20-regular'"
              aria-hidden="true"
            />
          </button>
        </div>
        <div v-if="!isMobileViewport" ref="metadataGutter" class="reels-view__metadata-gutter">
          <RouterLink
            v-if="showExternalMetadata && activeItem"
            class="reels-view__metadata"
            :to="{ name: 'folder', params: { slug: activeItem.folderSlug } }"
          >
            <Avatar
              class="reels-view__metadata-avatar"
              :name="activeFolderTitle"
              :src="activeFolder ? activeFolder.avatarUrl : activeItem.folderAvatarUrl ?? null"
            />
            <div class="reels-view__metadata-copy">
              <strong class="reels-view__metadata-title">{{ activeFolderTitle }}</strong>
              <p
                v-if="activeItem.caption?.trim()"
                class="reels-view__metadata-caption"
                :title="activeItem.caption"
              >
                {{ activeItem.caption }}
              </p>
              <div class="reels-view__source-line" :title="activeItem.filename">
                <span class="i-fluent-video-20-regular reels-view__source-icon" aria-hidden="true" />
                <span
                  ref="sourceViewport"
                  class="reels-view__source-viewport"
                  :class="{ 'reels-view__source-viewport--scrolling': sourceOverflows }"
                >
                  <span :key="activeItem.id" class="reels-view__source-track">
                    <span ref="sourceLabel" class="reels-view__source-label">{{ activeItem.filename }}</span>
                    <span v-if="sourceOverflows" aria-hidden="true">{{ activeItem.filename }}</span>
                  </span>
                </span>
              </div>
            </div>
          </RouterLink>
        </div>
      </div>

      <div v-if="!isMobileViewport" class="reels-view__right-column">
        <div ref="detailsGutter" class="reels-view__details-gutter" aria-hidden="true" />
        <ReelActionRail
          v-if="activeItem"
          class="reels-view__action-rail reels-view__action-rail--desktop"
          :class="desktopInfoPanelSideClass"
          :item="activeItem"
          :info-open="isInfoSidebarOpen"
          @toggle-info="handleInfoToggle"
        >
          <template #info-panel>
            <Transition name="reels-info-popup">
              <div v-if="isInfoSidebarOpen" data-test="info-shell" class="reels-view__info-shell">
                <ReelInfoSidebar
                  :item="activeItem"
                  :folder="activeFolder"
                  :anchor="desktopInfoSidebarAnchor"
                  :open="isInfoSidebarOpen"
                  @close="closeInfoSidebar"
                />
              </div>
            </Transition>
          </template>
        </ReelActionRail>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { RouterLink, useRoute, useRouter } from 'vue-router';

import Avatar from '../components/Avatar.vue';
import ReelActionRail from '../components/ReelActionRail.vue';
import ReelDeck from '../components/ReelDeck.vue';
import ReelInfoSidebar from '../components/ReelInfoSidebar.vue';
import { useAppStore } from '../stores/app';
import { useFoldersStore } from '../stores/folders';
import { useReelsStore } from '../stores/reels';
import { formatFolderTitle } from '../utils/folder-titles';

const route = useRoute();
const router = useRouter();
const appStore = useAppStore();
const foldersStore = useFoldersStore();
const reelsStore = useReelsStore();
const { t } = useI18n();
const deckElement = ref<InstanceType<typeof ReelDeck> | null>(null);
const isInfoSidebarOpen = ref(false);
const viewportWidth = ref(typeof window !== 'undefined' ? window.innerWidth : 0);
const viewportHeight = ref(typeof window !== 'undefined' ? window.innerHeight : 0);
const isMobileViewport = computed(() => viewportWidth.value < 768);
const railHintSuppressed = ref(false);
const railLeftAfterClick = ref(false);
const isHomeOverlay = computed(() => route.query.from === 'home' && Boolean(appStore.reelModalBackgroundPath));
const metadataGutter = ref<HTMLElement | null>(null);
const detailsGutter = ref<HTMLElement | null>(null);
const metadataFits = ref(false);
const detailsFit = ref(false);
const showExternalMetadata = computed(() =>
  viewportWidth.value >= 1152 && viewportWidth.value > viewportHeight.value && metadataFits.value
);
const sourceViewport = ref<HTMLElement | null>(null);
const sourceLabel = ref<HTMLElement | null>(null);
const sourceOverflows = ref(false);
const desktopInfoPanelSide = computed<'left' | 'right'>(() =>
  viewportWidth.value > viewportHeight.value && detailsFit.value ? 'right' : 'left'
);
const desktopInfoPanelSideClass = computed(() =>
  desktopInfoPanelSide.value === 'right'
    ? 'reels-view__action-rail--desktop-info-right'
    : 'reels-view__action-rail--desktop-info-left'
);
const desktopInfoSidebarAnchor = computed<'left' | 'right'>(() =>
  desktopInfoPanelSide.value === 'right' ? 'left' : 'right'
);

const activeItem = computed(() => reelsStore.activeItem);
// A landscape Reel in the standalone viewer takes the whole content area, but
// keeps a small breathing room around the card like the portrait layout.
const isLandscapeFill = computed(() => Boolean(
  activeItem.value && activeItem.value.width > activeItem.value.height && !showExternalMetadata.value
));
// Douyin-style ambient backdrop: a heavily blurred, darkened copy of the
// current Reel's poster fills the space the video itself does not cover. The
// deck reports the panel under the viewport centre while a swipe is still
// moving, so the backdrop changes with the gesture instead of after the snap.
const ambientPreviewId = ref<number | null>(null);
const ambientItem = computed(() => {
  const preview = ambientPreviewId.value;
  const previewItem = preview === null ? null : reelsStore.items.find((item) => item.id === preview);
  return previewItem ?? activeItem.value;
});
const ambientLayers = reactive([{ backgroundImage: '' }, { backgroundImage: '' }]);
const ambientVisibleLayer = ref(0);
let ambientSwapTimer = 0;

function handlePreviewChange(id: number) {
  ambientPreviewId.value = id;
}

watch(
  () => ambientItem.value?.thumbnailUrl ?? '',
  (url) => {
    if (!url) return;
    const target = 1 - ambientVisibleLayer.value;
    const style = `url(${JSON.stringify(url)})`;
    if (ambientLayers[ambientVisibleLayer.value].backgroundImage === style) return;
    ambientLayers[target].backgroundImage = style;
    ambientVisibleLayer.value = target;
    window.clearTimeout(ambientSwapTimer);
    // Drop the faded-out layer so only one blurred copy stays composited.
    ambientSwapTimer = window.setTimeout(() => {
      ambientLayers[1 - ambientVisibleLayer.value].backgroundImage = '';
    }, 320);
  },
  { immediate: true }
);
onBeforeUnmount(() => {
  window.clearTimeout(ambientSwapTimer);
});
const knownFolders = computed(() => [...foldersStore.items, ...Object.values(foldersStore.summaryBySlug)]);
const activeFolder = computed(() =>
  activeItem.value ? knownFolders.value.find((folder) => folder.slug === activeItem.value?.folderSlug) ?? null : null
);
const activeFolderTitle = computed(() => {
  const item = activeItem.value;
  return item ? formatFolderTitle(activeFolder.value ?? item, appStore.nestedFolderTitleFormat) : '';
});
let pendingDeckRouteId: string | null = null;
let latestRouteRequest = 0;
let loadingLinkedReel = false;

function activateHistorySession(historyState: unknown = window.history.state): boolean {
  const historyKey = (historyState as { reelSessionKey?: unknown } | null)?.reelSessionKey;
  const key = isHomeOverlay.value && typeof historyKey === 'string' && historyKey.startsWith('home:')
    ? historyKey
    : 'standalone';
  if (key === reelsStore.sessionKey) return false;

  // A history jump may reuse this component even when the URL is identical.
  // Invalidate work belonging to the old session before changing its queue.
  latestRouteRequest += 1;
  loadingLinkedReel = false;
  pendingDeckRouteId = null;
  reelsStore.activateSession(key);
  isInfoSidebarOpen.value = false;
  return true;
}

function handleHistoryPopstate(event: PopStateEvent) {
  // Ignore exits to Home/folders: onBeforeUnmount snapshots that session.
  if (!window.location.pathname.startsWith('/reels/') ||
      new URLSearchParams(window.location.search).get('from') !== 'home' ||
      !isHomeOverlay.value ||
      !activateHistorySession(event.state)) return;

  const incomingId = window.location.pathname.match(/^\/reels\/(\d+)\/?$/)?.[1];
  // Different URLs are handled by the route watcher after Vue Router updates.
  // Same-URL jumps don't trigger that watcher, so restore the active panel now.
  if (incomingId && route.params.id === incomingId) void openLinkedReel(incomingId);
}

function handleActiveChange(id: number) {
  // An in-flight explicit URL navigation takes precedence over stale scroll events.
  if (loadingLinkedReel) return;
  latestRouteRequest += 1;
  reelsStore.invalidatePendingOpenReel();
  reelsStore.setActiveReel(id);
  if (route.params.id !== String(id)) {
    pendingDeckRouteId = String(id);
    void router.replace({
      name: 'reels',
      params: { id: String(id) },
      query: route.query,
      ...(isHomeOverlay.value ? { state: { reelSessionKey: reelsStore.sessionKey } } : {})
    });
  }
}

function closeViewer() {
  if (!isHomeOverlay.value) return;
  const backgroundPath = appStore.reelModalBackgroundPath;
  if (window.history.state?.back === backgroundPath) {
    router.back();
  } else {
    void router.replace(backgroundPath ?? { name: 'home' });
  }
}

async function openLinkedReel(value: string) {
  const request = ++latestRouteRequest;
  loadingLinkedReel = true;
  reelsStore.error = null;
  const id = Number(value);
  if (!Number.isSafeInteger(id) || id <= 0) {
    reelsStore.invalidatePendingOpenReel();
    reelsStore.error = 'Invalid Reel ID';
    loadingLinkedReel = false;
    return;
  }

  try {
    const applied = await reelsStore.openReel(id);
    if (!applied || request !== latestRouteRequest || route.params.id !== value) return;
    await nextTick();
    if (request === latestRouteRequest && route.params.id === value) {
      deckElement.value?.scrollToReel(id);
    }
  } catch (error) {
    if (request === latestRouteRequest && route.params.id === value) {
      reelsStore.error = error instanceof Error ? error.message : 'Unable to load Reel';
    }
  } finally {
    if (request === latestRouteRequest) loadingLinkedReel = false;
  }
}

async function openReelsEntry() {
  const request = ++latestRouteRequest;
  // A cancelled deep-link load must not keep scroll-to-URL updates disabled.
  loadingLinkedReel = false;
  reelsStore.invalidatePendingOpenReel();
  reelsStore.error = null;
  await reelsStore.loadInitial();
  if (request !== latestRouteRequest || route.params.id) return;
  if (reelsStore.activeReelId !== null) {
    const id = String(reelsStore.activeReelId);
    pendingDeckRouteId = id;
    await router.replace({
      name: 'reels', params: { id }, query: route.query,
      ...(isHomeOverlay.value ? { state: { reelSessionKey: reelsStore.sessionKey } } : {})
    });
  }
}

watch(() => route.params.id, (value) => {
  activateHistorySession();
  if (value === pendingDeckRouteId) {
    pendingDeckRouteId = null;
    return;
  }
  pendingDeckRouteId = null;
  if (typeof value === 'string' && value.length > 0) {
    void openLinkedReel(value);
  } else {
    void openReelsEntry();
  }
});

async function handlePrefetch(activeIndex: number) {
  await reelsStore.prefetchIfNeeded(activeIndex);
}

function handleInfoToggle() {
  isInfoSidebarOpen.value = !isInfoSidebarOpen.value;
}

function toggleRail(event: MouseEvent) {
  (event.currentTarget as HTMLElement | null)?.blur();
  appStore.toggleReelsRail();
  railHintSuppressed.value = true;
  railLeftAfterClick.value = false;
}

function onRailEnter() {
  if (!railLeftAfterClick.value) return;
  railHintSuppressed.value = false;
  railLeftAfterClick.value = false;
}

function onRailLeave() {
  if (railHintSuppressed.value) railLeftAfterClick.value = true;
}

function closeInfoSidebar() {
  isInfoSidebarOpen.value = false;
}

function updateViewportMode() {
  viewportWidth.value = window.innerWidth;
  viewportHeight.value = window.innerHeight;
}

function shouldCaptureGlobalWheel(event: WheelEvent) {
  if (event.defaultPrevented || Math.abs(event.deltaY) < 0.5) {
    return false;
  }

  const target = event.target;
  if (!(target instanceof Element)) {
    return true;
  }

  if (target.closest('.sidebar, .collection-bookmark__popover')) {
    return false;
  }

  if (target.closest('input, textarea, select, [contenteditable="true"]')) {
    return false;
  }

  return true;
}

function handleGlobalWheel(event: WheelEvent) {
  if (!deckElement.value || !shouldCaptureGlobalWheel(event)) {
    return;
  }

  event.preventDefault();
  deckElement.value?.navigateByWheel(event.deltaY);
}

onMounted(async () => {
  activateHistorySession();
  window.addEventListener('popstate', handleHistoryPopstate);
  updateViewportMode();
  window.addEventListener('resize', updateViewportMode);
  window.addEventListener('wheel', handleGlobalWheel, { passive: false });
  const requestedId = route.params.id;
  if (typeof requestedId === 'string' && requestedId.length > 0) {
    await openLinkedReel(requestedId);
  } else {
    await openReelsEntry();
  }
});

onBeforeUnmount(() => {
  latestRouteRequest += 1;
  reelsStore.pauseSession();
  window.removeEventListener('popstate', handleHistoryPopstate);
  window.removeEventListener('resize', updateViewportMode);
  window.removeEventListener('wheel', handleGlobalWheel);
});

watch([metadataGutter, detailsGutter, viewportWidth, viewportHeight], ([metadata, details], _previous, onCleanup) => {
  const updateGutters = () => {
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    metadataFits.value = !!metadata && metadata.clientWidth >= 9 * rem;
    detailsFit.value = !!details && details.clientWidth >= 16 * rem;
  };

  updateGutters();
  if (typeof ResizeObserver !== 'undefined') {
    const observer = new ResizeObserver(updateGutters);
    if (metadata) observer.observe(metadata);
    if (details) observer.observe(details);
    onCleanup(() => observer.disconnect());
  }
}, { flush: 'post' });

watch([sourceViewport, sourceLabel], ([viewport, label], _previous, onCleanup) => {
  sourceOverflows.value = false;
  if (!viewport || !label) {
    return;
  }

  const measureOverflow = () => {
    sourceOverflows.value = label.scrollWidth > viewport.clientWidth;
  };
  measureOverflow();
  if (typeof ResizeObserver !== 'undefined') {
    const observer = new ResizeObserver(measureOverflow);
    observer.observe(viewport);
    observer.observe(label);
    onCleanup(() => observer.disconnect());
  }
}, { flush: 'post' });

watch(activeItem, (item) => {
  if (!item) {
    isInfoSidebarOpen.value = false;
  }
});
</script>

<style scoped>
.reels-view {
  position: relative;
  height: 100%;
  min-height: 100%;
  overflow: hidden;
  background: var(--bg);
  color: var(--text);
}

/* Blurred fill behind the portrait video. The oversized image plus scale
   keeps blur edges from revealing the solid background. In light appearance
   it becomes a soft white wash; in dark appearance a cinema-like backdrop.
   Both follow the app's appearance setting via the root data-theme attribute,
   so 浅色 / 深色 / 跟随系统 all stay in sync. */
.reels-view__ambient {
  position: absolute;
  inset: 0;
  z-index: 0;
  overflow: hidden;
  pointer-events: none;
  background: var(--bg);
}

.reels-view__ambient-media {
  position: absolute;
  inset: -12%;
  background-position: center;
  background-repeat: no-repeat;
  background-size: cover;
  filter: blur(58px) saturate(1.2) brightness(1.42);
  opacity: 0;
  transform: scale(1.08);
  transition: opacity 260ms ease;
}

.reels-view__ambient-media--visible {
  opacity: 1;
}

.reels-view__ambient-shade {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    rgba(255, 255, 255, 0.56) 0%,
    rgba(255, 255, 255, 0.34) 42%,
    rgba(255, 255, 255, 0.66) 100%
  );
}

:root[data-theme="dark"] .reels-view {
  --bg: #050505;
  --surface: rgba(24, 24, 26, 0.94);
  --surface-alt: rgba(255, 255, 255, 0.1);
  --surface-hover: rgba(255, 255, 255, 0.16);
  --border: rgba(255, 255, 255, 0.14);
  --text: #ffffff;
  --muted: rgba(255, 255, 255, 0.68);
  --shadow: 0 12px 30px rgba(0, 0, 0, 0.45);
  background: #050505;
}

:root[data-theme="dark"] .reels-view__ambient {
  background: #050505;
}

:root[data-theme="dark"] .reels-view__ambient-media {
  filter: blur(58px) saturate(1.35) brightness(0.68);
}

:root[data-theme="dark"] .reels-view__ambient-shade {
  background: linear-gradient(
    180deg,
    rgba(0, 0, 0, 0.3) 0%,
    rgba(0, 0, 0, 0.12) 42%,
    rgba(0, 0, 0, 0.55) 100%
  );
}

.reels-view__layout,
.reels-view__message-card {
  position: relative;
  z-index: 1;
}

.reels-view__close {
  position: absolute;
  z-index: 10;
  top: 0.5rem;
  right: 0.75rem;
  display: grid;
  place-items: center;
  width: 3rem;
  height: 3rem;
  padding: 0.375rem;
  border: 0;
  background: transparent;
  color: var(--text);
  cursor: pointer;
}

.reels-view__close svg {
  width: 2.125rem;
  height: 2.125rem;
}

.reels-view__close:focus-visible {
  outline: 2px solid var(--text);
  outline-offset: 2px;
  border-radius: 0.25rem;
}

.reels-view__rail-toggle {
  position: fixed;
  z-index: 40;
  top: 50%;
  left: var(--desktop-sidebar-width);
  display: grid;
  place-items: center start;
  width: 2.75rem;
  height: 8rem;
  transform: translateY(-50%);
  transition: left 200ms cubic-bezier(0.4, 0, 0.2, 1);
}

/* The handle always hugs the edge it belongs to: the sidebar while it is
   visible, the screen edge once the rail has slid away. */
.reels-view--rail-hidden .reels-view__rail-toggle {
  left: 0;
}

.reels-view__rail-button {
  display: grid;
  place-items: center;
  width: 1.45rem;
  height: 2.9rem;
  padding: 0;
  border: 0;
  /* A half circle: the flat side sits against the sidebar or screen edge. */
  border-radius: 0 999px 999px 0;
  background: var(--bg);
  color: var(--text);
  box-shadow: 2px 0 12px rgba(15, 20, 25, 0.16);
  opacity: 0;
  transform: scale(0.96);
  transition:
    opacity 120ms ease,
    transform 160ms cubic-bezier(0.34, 1.3, 0.64, 1),
    background-color 120ms ease;
  cursor: pointer;
}

.reels-view__rail-toggle:hover .reels-view__rail-button,
.reels-view__rail-toggle:focus-within .reels-view__rail-button {
  opacity: 1;
  transform: scale(1);
}

.reels-view__rail-toggle--suppressed .reels-view__rail-button,
.reels-view__rail-toggle--suppressed:hover .reels-view__rail-button,
.reels-view__rail-toggle--suppressed:focus-within .reels-view__rail-button {
  opacity: 0;
  transform: scale(0.96);
  pointer-events: none;
}

.reels-view__rail-button:active {
  transform: scale(0.94);
}

.reels-view__rail-button:hover {
  background: color-mix(in srgb, var(--text) 17%, var(--bg));
}

.reels-view__rail-button:focus-visible {
  outline: 2px solid var(--text);
  outline-offset: 3px;
}

.reels-view__rail-icon {
  width: 1.15rem;
  height: 1.15rem;
}

/* In a Home-opened viewer the sidebar is covered, so the Close button and
   navigation arrows share a dedicated lane near the right viewport edge. */
@media (min-width: 768px) {
  .reels-view--home-overlay .reels-view__close {
    top: calc(0.75rem + 5px);
    right: calc(clamp(1rem, 3.5vw, 2.5rem) - 0.125rem);
  }

  .reels-view--home-overlay .reels-view__close svg {
    width: 2rem;
    height: 2rem;
  }

  .reels-view--home-overlay .reels-view__layout {
    --reels-nav-inset: 0.5rem;
  }
}

/* Only portrait monitors retain the wider video-to-action spacing.
   On landscape desktop, bring the action rail 10px closer than before. */
@media (min-width: 768px) and (orientation: landscape) {
  .reels-view--home-overlay .reels-view__layout {
    --reels-rail-adjustment: calc(1.5rem - 10px);
  }
}

/* A landscape Reel takes over the whole window: the stage loses its side
   column and the action rail floats over the picture instead of reserving
   space next to it. This follows the video orientation, so it also applies
   on portrait monitors when the active Reel itself is landscape. */
@media (min-width: 768px) {
  .reels-view__layout.reels-view__layout--active-landscape {
    --reels-desktop-stage-width: 100%;
    --reels-active-stage-width: 100%;
    --reels-active-stage-height: 100cqh;
    --reels-desktop-column-gap: 0px;
    grid-template-columns: minmax(0, 1fr);
  }


  .reels-view__layout--active-landscape .reels-view__right-column {
    left: auto;
    right: clamp(0.5rem, 1.2vw, 1.1rem);
    height: 100%;
    z-index: 6;
    transform: translateY(-50%);
    transition: transform 180ms cubic-bezier(0.4, 0, 0.2, 1);
    will-change: transform;
  }

  /* Hiding the left rail shifts the video centre by half the sidebar width.
     Move the floating action rail and its expand button by the same amount
     so they stay attached to the picture instead of pinned to the edge. */
  .reels-view--rail-hidden .reels-view__layout--active-landscape .reels-view__right-column {
    transform: translate(calc(-1 * var(--desktop-content-compensation)), -50%);
  }

  /* Landscape Reels put the rail on top of the picture. Follow the theme
     instead of forcing white: dark icons in light appearance, light icons in
     dark appearance, with a shadow so they stay readable over the frame. */
  .reels-view__layout.reels-view__layout--active-landscape .reels-view__action-rail--desktop :deep(.reel-action-rail__button:not(.reel-action-rail__button--liked)),
  .reels-view__layout.reels-view__layout--active-landscape .reels-view__action-rail--desktop :deep(.collection-bookmark__button) {
    color: var(--text);
    filter: drop-shadow(0 6px 16px rgba(0, 0, 0, 0.28));
  }

  .reels-view__layout.reels-view__layout--active-landscape .reels-view__action-rail--desktop :deep(.reel-action-rail__button:not(.reel-action-rail__button--liked):hover:not(:disabled)),
  .reels-view__layout.reels-view__layout--active-landscape .reels-view__action-rail--desktop :deep(.collection-bookmark__button:hover:not(:disabled)) {
    color: var(--text);
  }
}

.reels-view__layout {
  --reels-desktop-rail-width: 3.8rem;
  --reels-desktop-column-gap: 0.5rem;
  --reel-stage-block-gap: 0.75rem;
  --reel-stage-inline-gap: 1.25rem;
  --reels-nav-clearance: 3.5rem;
  --reels-nav-inset: 0.5rem;
  --reels-nav-button-size: 0px;
  --reels-details-offset: 2.05rem;
  --reels-details-width: 0px;
  --reels-metadata-gap: 3.5rem;
  --reels-metadata-width: 0px;
  --reels-desktop-stage-width: 24.4rem;
  --reels-active-block-limit: calc(100cqh - var(--reel-stage-block-gap));
  --reels-rail-adjustment: 2rem;
  --reels-active-stage-width: min(var(--reels-desktop-stage-width), calc(var(--reels-active-block-limit) * var(--reels-active-stage-ratio)));
  --reels-active-stage-height: calc(var(--reels-active-stage-width) / var(--reels-active-stage-ratio));
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, var(--reels-desktop-stage-width)) var(--reels-desktop-rail-width);
  column-gap: var(--reels-desktop-column-gap);
  justify-content: center;
  align-items: center;
  height: 100%;
  min-height: 100%;
  width: 100%;
  padding: 0 0.75rem;
  container-type: size;
}

@supports (width: 1cqw) {
  .reels-view__layout {
    /* Keep the deck width fixed while individual Reels choose their own aspect ratio. */
    --reels-desktop-stage-width: min(
      calc((100cqh - var(--reel-stage-block-gap)) * 16 / 9),
      calc(100cqw - var(--reels-desktop-rail-width) - var(--reels-desktop-column-gap) - var(--reels-nav-clearance))
    );
    --reels-metadata-width: clamp(
      0px,
      calc(
        (100cqw - var(--reels-active-stage-width) - var(--reels-desktop-rail-width) - var(--reels-desktop-column-gap)) / 2
        - var(--reels-metadata-gap) - (var(--desktop-sidebar-expanded-width) - var(--desktop-sidebar-width)) - 0.75rem
      ),
      15.5rem
    );
    --reels-details-width: max(
      0px,
      calc(
        (100cqw - var(--reels-desktop-stage-width) - var(--reels-desktop-column-gap)) / 2
        - var(--reels-details-offset) - var(--reels-nav-inset) - var(--reels-nav-button-size)
      )
    );
  }
}

@supports (width: 1cqw) {
  @media (min-width: 768px) and (orientation: portrait) {
    .reels-view {
      container-type: size;
    }

    .reels-view__layout {
      --reel-deck-top-inset: 1rem;
      --reel-deck-panel-gap: 2rem;
      --reels-active-block-limit: calc(100cqh - var(--reel-stage-block-gap));
      --reel-stage-gap: 0px;
      --reel-stage-inline-gap: 0px;
      --reels-action-rail-align: start;
      --reels-action-rail-start: 0.62;
      --reels-portrait-left-inset: 0.75rem;
      /* Square and wide videos need their action rail between the stage and arrow lane. */
      --reels-rail-adjustment: -1.5rem;
      --reels-portrait-arrow-gutter: calc(var(--reels-nav-inset) + var(--reels-nav-button-size) + 0.5rem);
      --reels-desktop-stage-width: min(
        calc((100cqh - var(--reel-stage-block-gap)) * 16 / 9),
        calc(
          100cqw - var(--reels-portrait-left-inset) - var(--reels-portrait-arrow-gutter)
          - var(--reels-desktop-rail-width) - var(--reels-desktop-column-gap)
        )
      );
      container-type: normal;
      /* Preserve the docked sidebar and center the content in the remaining space. */
      justify-content: center;
      padding-inline: var(--reels-portrait-left-inset) var(--reels-portrait-arrow-gutter);
    }

    /* Instagram's Home overlay is full-bleed (no sidebar). Balance its
       video, action rail and arrows in three distinct horizontal lanes.
       Standalone /reels/:id retains the original sidebar-aware geometry. */
    .reels-view--home-overlay .reels-view__layout {
      --reels-portrait-left-inset: clamp(1.25rem, 8vw, 5.5rem);
      --reels-portrait-arrow-gutter: calc(var(--reels-nav-inset) + var(--reels-nav-button-size) + 1rem);
      --reels-metadata-width: 0px;
      --reels-rail-adjustment: -1rem;
    }

    /* A portrait Reel may reveal the next panel; this only positions its external rail. */
    .reels-view__layout--active-portrait {
      --reels-rail-adjustment: -2.25rem;
      --reels-active-block-limit: calc(88cqh - var(--reel-deck-top-inset) - var(--reel-deck-panel-gap));
    }

    .reels-view--home-overlay .reels-view__layout--active-portrait {
      --reels-rail-adjustment: -1rem;
    }

  }
}

.reels-view__deck-shell {
  position: relative;
  height: 100%;
  min-height: 0;
  min-width: 0;
}

.reels-view__metadata-gutter {
  position: absolute;
  right: calc((var(--reels-desktop-stage-width) + var(--reels-active-stage-width)) / 2 + var(--reels-metadata-gap));
  bottom: calc((100% - var(--reels-active-stage-height)) / 2 + 1.625rem);
  width: var(--reels-metadata-width);
}

.reels-view__metadata {
  display: flex;
  align-items: flex-end;
  gap: 0.875rem;
  color: var(--text);
  border-radius: 0.5rem;
}

.reels-view__metadata:focus-visible {
  outline: 2px solid var(--text);
  outline-offset: 4px;
}

.reels-view__metadata-avatar {
  flex: none;
  width: 2rem;
  height: 2rem;
}

.reels-view__metadata-copy {
  flex: 1;
  min-width: 0;
}

.reels-view__metadata-title,
.reels-view__metadata-caption {
  display: block;
  overflow: hidden;
  margin: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.reels-view__metadata-title {
  font-size: 0.95rem;
  font-weight: 700;
  line-height: 1.25;
}

.reels-view__metadata:hover .reels-view__metadata-title {
  text-decoration: underline;
}

.reels-view__metadata-caption,
.reels-view__source-line {
  color: var(--muted);
  font-size: 0.8rem;
  line-height: 1.35;
}

.reels-view__source-line {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  margin-top: 0.2rem;
}

.reels-view__source-icon {
  flex: none;
  width: 0.875rem;
  height: 0.875rem;
}

.reels-view__source-viewport {
  display: block;
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
}

.reels-view__source-track {
  display: flex;
  gap: 1rem;
  width: max-content;
}

.reels-view__source-viewport--scrolling {
  mask-image: linear-gradient(to right, transparent, #000 0.5rem, #000 calc(100% - 0.5rem), transparent);
}

.reels-view__source-viewport--scrolling .reels-view__source-track {
  animation: reels-source-scroll 16s linear infinite;
}

.reels-view__metadata:hover .reels-view__source-track,
.reels-view__metadata:focus-visible .reels-view__source-track {
  animation-play-state: paused;
}

@keyframes reels-source-scroll {
  from { transform: translateX(0); }
  to { transform: translateX(calc(-50% - 0.5rem)); }
}

@media (prefers-reduced-motion: reduce) {
  .reels-view__rail-toggle,
  .reels-view__right-column,
  .reels-view__rail-button,
  .reels-view__ambient-media {
    transition-duration: 0.01ms;
  }

  .reels-view__source-viewport--scrolling {
    mask-image: none;
  }

  .reels-view__source-viewport--scrolling .reels-view__source-track {
    display: block;
    width: auto;
    animation: none;
  }

  .reels-view__source-label {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .reels-view__source-track > [aria-hidden] {
    display: none;
  }
}

.reels-view__right-column {
  position: absolute;
  top: 50%;
  left: calc(
    (100% - var(--reels-desktop-stage-width) - var(--reels-desktop-rail-width) - var(--reels-desktop-column-gap)) / 2
    + (var(--reels-desktop-stage-width) + var(--reels-active-stage-width)) / 2
    + var(--reels-desktop-column-gap) + var(--reels-rail-adjustment)
  );
  transform: translateY(-50%);
  pointer-events: none;
  display: grid;
  justify-items: center;
  align-self: var(--reels-action-rail-align, center);
  width: var(--reels-desktop-rail-width);
  height: var(--reels-active-stage-height);
  padding-top: clamp(
    0px,
    calc(var(--reels-active-stage-height) * var(--reels-action-rail-start, 0.43)),
    calc(var(--reels-active-stage-height) - 17.5rem)
  );
  padding-bottom: 1rem;
}

.reels-view__action-rail--desktop {
  pointer-events: auto;
  --collection-bookmark-icon-size: 1.6rem;
  align-self: start;
  gap: 1.25rem;
}

.reels-view__action-rail--desktop :deep(.reel-action-rail__button:not(.reel-action-rail__button--liked)) {
  color: var(--text);
}

.reels-view__action-rail--desktop :deep(.reel-action-rail__icon) {
  width: 1.6rem;
  height: 1.6rem;
}

.reels-view__action-rail--desktop :deep(.reel-action-rail__info-wrap) {
  position: static;
}

.reels-view__action-rail--desktop :deep(.reel-action-rail__info-panel) {
  top: 50%;
  bottom: auto;
  transform: translateY(-50%);
}

.reels-view__action-rail--desktop-info-left :deep(.reel-action-rail__info-panel) {
  right: calc(50% + var(--reels-details-offset));
  left: auto;
}

.reels-view__action-rail--desktop-info-right :deep(.reel-action-rail__info-panel) {
  left: calc(50% + var(--reels-details-offset));
  right: auto;
}

.reels-view__details-gutter {
  position: absolute;
  width: var(--reels-details-width);
  height: 0;
  pointer-events: none;
}

.reels-view__action-rail--desktop-info-right :deep(.reels-info-sidebar) {
  max-width: var(--reels-details-width);
}

.reels-view__action-rail--mobile {
  margin-bottom: 0;
}

.reels-view__info-shell {
  display: block;
}

.reels-view__action-rail--mobile :deep(.reel-action-rail__button),
.reels-view__action-rail--mobile :deep(.collection-bookmark__button) {
  color: rgba(255, 255, 255, 0.96);
  filter: drop-shadow(0 6px 16px rgba(0, 0, 0, 0.28));
}

.reels-view__action-rail--mobile :deep(.reel-action-rail__button:hover:not(:disabled)),
.reels-view__action-rail--mobile :deep(.collection-bookmark__button:hover:not(:disabled)) {
  color: #fff;
}

.reels-view__action-rail--mobile :deep(.reel-action-rail__info-panel) {
  right: calc(100% + 0.75rem);
  bottom: 0;
  left: auto;
}

.reels-view__message-card {
  display: grid;
  gap: 0.75rem;
  width: min(100%, 30rem);
  margin: 0 auto;
  padding: 2rem 1.5rem;
  border: 1px solid var(--border);
  border-radius: 1.4rem;
  background: var(--surface);
  box-shadow: var(--shadow);
}

.reels-view__eyebrow {
  margin: 0;
  font-size: 0.73rem;
  font-weight: 800;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--muted);
}

.reels-view__title {
  margin: 0;
  font-size: 1.55rem;
  font-weight: 700;
  letter-spacing: -0.04em;
  color: var(--text);
}

.reels-view__message {
  margin: 0;
  font-size: 0.96rem;
  line-height: 1.6;
  color: var(--muted);
}
/* Every Reel enters the viewport at its final size. The deck always spans the
   full content width; each card is centred inside it by its own aspect ratio. */
@media (min-width: 768px) {
  .reels-view .reels-view__layout {
    --reels-desktop-stage-width: 100%;
    --reels-active-stage-width: 100%;
    --reels-active-stage-height: 100cqh;
    --reels-desktop-column-gap: 0px;
    grid-template-columns: minmax(0, 1fr);
  }

  .reels-view .reels-view__right-column {
    left: auto;
    right: clamp(0.5rem, 1.2vw, 1.1rem);
    height: 100%;
    z-index: 6;
    transform: translateY(-50%);
    /* Keep the collapse shift smooth, but never animate between Reels: both
       orientations resolve to the same transform once the rail is hidden. */
    transition: transform 180ms cubic-bezier(0.4, 0, 0.2, 1);
  }

  /* The rail-hidden class sits on the same element as .reels-view, so this
     selector needs the compound form; as a descendant selector it never
     matched and portrait Reels kept the unshifted rail. */
  .reels-view.reels-view--rail-hidden .reels-view__right-column {
    transform: translate(calc(-1 * var(--desktop-content-compensation)), -50%);
  }
}

@media (max-width: 767.98px) {
  .reels-view__layout {
    display: block;
    padding: 0;
  }

  .reels-view__deck-shell {
    height: 100%;
    min-height: 100%;
  }

  .reels-view__message-card {
    width: calc(100% - 1.5rem);
    margin: 1rem auto;
    padding: 1.55rem 1.15rem;
  }
}

.reels-info-popup-enter-active,
.reels-info-popup-leave-active {
  transition: opacity 0.18s ease;
}

.reels-info-popup-enter-from,
.reels-info-popup-leave-to {
  opacity: 0;
}
</style>
