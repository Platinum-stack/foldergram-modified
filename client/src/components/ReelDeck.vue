<template>
  <section
    ref="scrollerElement"
    class="reel-deck"
    :class="{ 'reel-deck--tail-portrait': lastItem && lastItem.height > lastItem.width }"
    :style="{ '--reel-last-ratio': lastRatio }"
    :aria-label="t('reels.view.feedAria')"
    @scroll="handleScroll"
  >
    <div v-if="!items.length || awaitingActiveItem" class="reel-deck__panel reel-deck__panel--portrait" style="--reel-item-ratio: 0.5625">
      <ReelStage :width="9" :height="16"><ReelSkeleton /></ReelStage>
    </div>
    <div
      v-for="(item, index) in items"
      v-show="!awaitingActiveItem"
      :key="item.id"
      :ref="setPanelRef(item.id)"
      class="reel-deck__panel"
      :data-reel-id="item.id"
      :class="{ 'reel-deck__panel--portrait': item.height > item.width }"
      :style="{ '--reel-item-ratio': item.width > 0 && item.height > 0 ? item.width / item.height : 9 / 16 }"
    >
      <ReelPlayerCard
        v-if="Math.abs(index - renderedActiveIndex) <= 2"
        :item="item"
        :folder="folderLookup.get(item.folderSlug) ?? null"
        :active="item.id === activeReelId"
        :preload="index === renderedActiveIndex + 1"
        :video-preparation="videoPreparation"
        :next-video-playback-url="item.id === activeReelId ? items[index + 1]?.videoPlaybackUrl ?? undefined : undefined"
        :external-metadata="externalMetadata"
      >
        <template v-if="item.id === activeReelId" #mobile-action-rail>
          <slot
            name="mobile-action-rail"
            :item="item"
            :folder="folderLookup.get(item.folderSlug) ?? null"
          />
        </template>
      </ReelPlayerCard>
    </div>

    <div
      v-if="loading && items.length > 0"
      class="reel-deck__panel"
      :class="{ 'reel-deck__panel--portrait': lastItem && lastItem.height > lastItem.width }"
      :style="{ '--reel-item-ratio': lastRatio }"
      role="status"
      :aria-label="t('reels.view.loadingMore')"
    >
      <ReelStage :width="lastItem?.width ?? 9" :height="lastItem?.height ?? 16">
        <ReelSkeleton :loading-more="true" :poster="lastItem?.thumbnailUrl" />
      </ReelStage>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, type ComponentPublicInstance } from 'vue';
import { useI18n } from 'vue-i18n';

import type { FeedItem, FolderSummary } from '../types/api';
import { ReelVideoPreparation } from '../utils/local-video-provider';
import { getActiveReelId, shouldPrefetchReels } from '../utils/reels';
import ReelPlayerCard from './ReelPlayerCard.vue';
import ReelStage from './ReelStage.vue';
import ReelSkeleton from './ReelSkeleton.vue';

const { t } = useI18n();

const props = defineProps<{
  items: FeedItem[];
  folders: FolderSummary[];
  activeReelId: number | null;
  loading?: boolean;
  externalMetadata?: boolean;
}>();

const emit = defineEmits<{
  activeChange: [id: number];
  previewChange: [id: number];
  prefetch: [activeIndex: number];
}>();

const scrollerElement = ref<HTMLElement | null>(null);
const panelElements = new Map<number, HTMLElement>();
const videoPreparation = new ReelVideoPreparation();
const folderLookup = computed(() => new Map(props.folders.map((folder) => [folder.slug, folder])));
// Keep all panels' snap geometry, but mount media players only near the
// active panel. Full-library Random/Recent paging must not mount 1,000 videos.
const renderedActiveIndex = computed(() => {
  const index = props.items.findIndex(item => item.id === props.activeReelId);
  return index >= 0 ? index : 0;
});
const awaitingActiveItem = computed(() => props.activeReelId !== null && !props.items.some(item => item.id === props.activeReelId));
const lastItem = computed(() => props.items.at(-1) ?? null);
const lastRatio = computed(() => lastItem.value && lastItem.value.width > 0 && lastItem.value.height > 0
  ? lastItem.value.width / lastItem.value.height
  : 9 / 16);

// The skeleton and the ambient backdrop paint their covers as CSS backgrounds,
// which only start downloading when they become visible. Warming them for the
// surrounding Reels keeps a swipe from flashing a blank panel.
const PRELOAD_RADIUS = 3;
const MAX_PRELOADED_COVERS = 240;
const preloadedCovers = new Set<string>();

function preloadNearbyCovers(activeIndex: number) {
  if (activeIndex < 0) return;
  if (preloadedCovers.size > MAX_PRELOADED_COVERS) preloadedCovers.clear();

  for (let index = activeIndex - PRELOAD_RADIUS; index <= activeIndex + PRELOAD_RADIUS; index += 1) {
    const url = props.items[index]?.thumbnailUrl;
    if (!url || preloadedCovers.has(url)) continue;
    preloadedCovers.add(url);
    const image = new Image();
    image.decoding = 'async';
    image.src = url;
  }
}

let resizeObserver: ResizeObserver | null = null;
let scrollFrame = 0;
let scrollAnimation = 0;
let previewFrame = 0;
let previewIndex = -1;
let navigationLock = false;
let navigationFallbackTimer = 0;
let navigationSettleTimer = 0;
let wheelDeltaAccumulator = 0;
let fullscreenFreezeTimer = 0;
let fullscreenSuppressed = false;

const WHEEL_NAVIGATION_THRESHOLD = 28;
const NAVIGATION_SETTLE_DELAY_MS = 120;
const NAVIGATION_FALLBACK_DELAY_MS = 420;

function setPanelRef(id: number) {
  return (element: Element | ComponentPublicInstance | null) => {
    if (element instanceof HTMLElement) {
      panelElements.set(id, element);
      return;
    }

    panelElements.delete(id);
  };
}

function updateActiveReel() {
  scrollFrame = 0;

  if (fullscreenSuppressed) {
    return;
  }

  const scroller = scrollerElement.value;
  if (!scroller || props.items.length === 0 || awaitingActiveItem.value) {
    return;
  }

  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(scroller);
  const topInset = parseFloat(scrollPaddingTop) || 0;
  const bottomInset = parseFloat(scrollPaddingBottom) || 0;
  const activeReelId = getActiveReelId(
    props.items
      .map((item) => {
        const panel = panelElements.get(item.id);
        if (!panel) {
          return null;
        }

        return {
          id: item.id,
          offsetTop: panel.offsetTop,
          offsetHeight: panel.offsetHeight
        };
      })
      .filter((panel): panel is { id: number; offsetTop: number; offsetHeight: number } => panel !== null),
    scroller.scrollTop + topInset,
    scroller.clientHeight - topInset - bottomInset
  );
  if (activeReelId === null) {
    return;
  }

  if (activeReelId !== props.activeReelId) {
    emit('activeChange', activeReelId);
  }

  const activeIndex = props.items.findIndex((item) => item.id === activeReelId);
  if (activeIndex >= 0 && activeIndex !== previewIndex) {
    previewIndex = activeIndex;
    emit('previewChange', activeReelId);
  }
  if (shouldPrefetchReels(activeIndex, props.items.length)) {
    emit('prefetch', activeIndex);
  }
}

function scheduleActiveUpdate() {
  if (scrollFrame !== 0) {
    return;
  }

  scrollFrame = window.requestAnimationFrame(updateActiveReel);
}

// The ambient backdrop follows the panel under the viewport centre while a
// gesture is still moving, so the blurred cover changes with the swipe instead
// of after the snap. Only the backdrop previews; the layout and the playing
// Reel keep switching once the scroll settles.
function updatePreviewReel() {
  previewFrame = 0;
  const scroller = scrollerElement.value;
  if (!scroller || props.items.length === 0) {
    return;
  }

  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(scroller);
  const topInset = parseFloat(scrollPaddingTop) || 0;
  const bottomInset = parseFloat(scrollPaddingBottom) || 0;
  const center = scroller.scrollTop + topInset +
    Math.max(0, scroller.clientHeight - topInset - bottomInset) / 2;

  if (previewIndex < 0) {
    const activeIndex = props.items.findIndex(item => item.id === props.activeReelId);
    previewIndex = activeIndex >= 0 ? activeIndex : 0;
  }

  // A gesture moves at most a couple of panels per frame, so a small window
  // around the previous match avoids measuring the whole library every frame.
  const start = Math.max(0, previewIndex - 4);
  const end = Math.min(props.items.length - 1, previewIndex + 4);
  let bestIndex = previewIndex;
  let bestDistance = Infinity;
  for (let index = start; index <= end; index += 1) {
    const panel = panelElements.get(props.items[index].id);
    if (!panel) {
      continue;
    }
    const distance = Math.abs(panel.offsetTop + panel.offsetHeight / 2 - center);
    if (distance < bestDistance) {
      bestDistance = distance;
      bestIndex = index;
    }
  }

  if (bestIndex === previewIndex) {
    return;
  }
  previewIndex = bestIndex;
  emit('previewChange', props.items[bestIndex].id);
}

function schedulePreviewUpdate() {
  if (previewFrame !== 0) {
    return;
  }

  previewFrame = window.requestAnimationFrame(updatePreviewReel);
}

function clearNavigationTimers() {
  if (navigationFallbackTimer !== 0) {
    window.clearTimeout(navigationFallbackTimer);
    navigationFallbackTimer = 0;
  }

  if (navigationSettleTimer !== 0) {
    window.clearTimeout(navigationSettleTimer);
    navigationSettleTimer = 0;
  }
}

function unlockNavigation() {
  clearNavigationTimers();
  navigationLock = false;
  wheelDeltaAccumulator = 0;
}

function scheduleNavigationFallbackUnlock() {
  if (navigationFallbackTimer !== 0) {
    window.clearTimeout(navigationFallbackTimer);
  }

  navigationFallbackTimer = window.setTimeout(() => {
    unlockNavigation();
  }, NAVIGATION_FALLBACK_DELAY_MS);
}

function scheduleNavigationSettleUnlock() {
  if (navigationSettleTimer !== 0) {
    window.clearTimeout(navigationSettleTimer);
  }

  navigationSettleTimer = window.setTimeout(() => {
    unlockNavigation();
  }, NAVIGATION_SETTLE_DELAY_MS);
}

function handleScroll() {
  // The backdrop preview has to track the finger even while the deck drives
  // its own snap animation, so it is scheduled before the navigation guard.
  schedulePreviewUpdate();

  if (navigationLock) {
    scheduleNavigationSettleUnlock();
  }

  // Active panels are resolved once the custom scroll animation settles, so a
  // smooth wheel gesture cannot flip layouts halfway through the movement.
  if (scrollAnimation !== 0) {
    return;
  }

  scheduleActiveUpdate();
}

function cancelScrollAnimation() {
  if (scrollAnimation !== 0) {
    window.cancelAnimationFrame(scrollAnimation);
    scrollAnimation = 0;
  }

  const scroller = scrollerElement.value;
  if (scroller) {
    scroller.style.scrollSnapType = '';
    scroller.style.scrollBehavior = '';
  }
}

function realignToActiveReel() {
  const scroller = scrollerElement.value;
  if (!scroller) return;

  const activeItem = props.items.find((item) => item.id === props.activeReelId);
  const panel = activeItem ? panelElements.get(activeItem.id) : null;
  if (!panel) return;

  const topInset = parseFloat(getComputedStyle(scroller).scrollPaddingTop) || 0;
  const target = panel.offsetTop - topInset;
  if (Math.abs(scroller.scrollTop - target) < 1) return;

  scroller.scrollTo({ top: target, behavior: 'instant' });
}

function restoreFullscreenDeck() {
  window.clearTimeout(fullscreenFreezeTimer);
  fullscreenFreezeTimer = 0;
  window.removeEventListener('resize', handleFullscreenResize);

  const scroller = scrollerElement.value;
  if (scroller) {
    scroller.style.scrollSnapType = '';
    scroller.style.scrollBehavior = '';
  }

  fullscreenSuppressed = false;
  scheduleActiveUpdate();
}

function holdDeckDuringFullscreen() {
  const scroller = scrollerElement.value;
  if (!scroller) return;

  // Fullscreen changes every panel's height. Mandatory snap would otherwise
  // animate the deck to a new snap point, which reads as the page bouncing.
  fullscreenSuppressed = true;
  cancelScrollAnimation();
  scroller.style.scrollSnapType = 'none';
  scroller.style.scrollBehavior = 'auto';
  realignToActiveReel();

  window.removeEventListener('resize', handleFullscreenResize);
  window.addEventListener('resize', handleFullscreenResize);

  window.clearTimeout(fullscreenFreezeTimer);
  fullscreenFreezeTimer = window.setTimeout(restoreFullscreenDeck, 160);
}

function handleFullscreenResize() {
  realignToActiveReel();
  window.clearTimeout(fullscreenFreezeTimer);
  fullscreenFreezeTimer = window.setTimeout(restoreFullscreenDeck, 160);
}

function handleFullscreenChange() {
  holdDeckDuringFullscreen();
}

function scrollToIndex(index: number, behavior: ScrollBehavior = 'smooth') {
  const nextItem = props.items[index];
  const scroller = scrollerElement.value;
  if (!nextItem || !scroller) {
    return;
  }

  const panel = panelElements.get(nextItem.id);
  if (!panel) {
    return;
  }

  const topInset = parseFloat(getComputedStyle(scroller).scrollPaddingTop) || 0;
  const target = panel.offsetTop - topInset;
  cancelScrollAnimation();

  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (behavior === 'instant' || reducedMotion) {
    // `scrollTop = value` still follows the container's CSS smooth behavior.
    // Use the explicit instant behavior so restoring a far-away Reel does not
    // animate through the whole feed.
    scroller.scrollTo({ top: target, behavior: 'instant' });
    scheduleActiveUpdate();
    return;
  }

  const start = scroller.scrollTop;
  const distance = target - start;
  if (Math.abs(distance) < 1) {
    scroller.scrollTo({ top: target, behavior: 'instant' });
    scheduleActiveUpdate();
    return;
  }

  // Drive the easing ourselves. Native smooth scrolling fights the mandatory
  // scroll-snap container and produces uneven steps on trackpads and wheels.
  const duration = Math.min(360, Math.max(220, 180 + Math.abs(distance) * 0.12));
  const startedAt = performance.now();
  scroller.style.scrollSnapType = 'none';
  scroller.style.scrollBehavior = 'auto';

  const tick = (now: number) => {
    const progress = Math.min(1, (now - startedAt) / duration);
    const eased = 1 - (1 - progress) ** 4;
    scroller.scrollTop = start + distance * eased;

    if (progress < 1) {
      scrollAnimation = window.requestAnimationFrame(tick);
      return;
    }

    scrollAnimation = 0;
    scroller.style.scrollSnapType = '';
    scroller.style.scrollBehavior = '';
    scheduleActiveUpdate();
  };

  scrollAnimation = window.requestAnimationFrame(tick);
}

function navigateByOffset(offset: number) {
  if (navigationLock) {
    return;
  }

  const activeIndex = props.items.findIndex((item) => item.id === props.activeReelId);
  if (activeIndex < 0) {
    return;
  }

  const nextIndex = Math.min(props.items.length - 1, Math.max(0, activeIndex + offset));
  if (nextIndex === activeIndex) {
    wheelDeltaAccumulator = 0;
    // A bounded overlap batch can add no panels. Allow a deliberate Next
    // interaction at the tail to resume fetching from its advanced cursor.
    if (offset > 0) emit('prefetch', activeIndex);
    return;
  }

  navigationLock = true;
  wheelDeltaAccumulator = 0;
  scheduleNavigationFallbackUnlock();
  scrollToIndex(nextIndex);
}

function scrollToReel(id: number) {
  const index = props.items.findIndex((item) => item.id === id);
  if (index >= 0) {
    scrollToIndex(index, 'instant');
    scheduleActiveUpdate();
  }
}

function goToPrevious() {
  navigateByOffset(-1);
}

function goToNext() {
  navigateByOffset(1);
}

function navigateByWheel(deltaY: number) {
  if (!Number.isFinite(deltaY) || deltaY === 0 || navigationLock) {
    return;
  }

  wheelDeltaAccumulator += deltaY;
  if (Math.abs(wheelDeltaAccumulator) < WHEEL_NAVIGATION_THRESHOLD) {
    return;
  }

  navigateByOffset(wheelDeltaAccumulator > 0 ? 1 : -1);
}

function isEditableTarget(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && Boolean(target.closest('input, textarea, select, button, a, [contenteditable="true"]'));
}

function handleKeydown(event: KeyboardEvent) {
  if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || isEditableTarget(event.target)) {
    return;
  }

  const activeIndex = props.items.findIndex((item) => item.id === props.activeReelId);
  if (activeIndex < 0) {
    return;
  }

  if (event.key === 'ArrowDown' || event.key === 'PageDown') {
    event.preventDefault();
    navigateByOffset(1);
    return;
  }

  if (event.key === 'ArrowUp' || event.key === 'PageUp') {
    event.preventDefault();
    navigateByOffset(-1);
  }
}

watch(
  () => props.items.map((item) => item.id),
  async () => {
    previewIndex = -1;
    await nextTick();
    scheduleActiveUpdate();
    schedulePreviewUpdate();

    if (resizeObserver) {
      resizeObserver.disconnect();
      const scroller = scrollerElement.value;
      if (scroller) {
        resizeObserver.observe(scroller);
      }

      for (const panel of panelElements.values()) {
        resizeObserver.observe(panel);
      }
    }
  },
  {
    immediate: true
  }
);

watch(
  () => props.activeReelId,
  () => {
    scheduleActiveUpdate();
  }
);

watch(
  () => [renderedActiveIndex.value, props.items.length] as const,
  ([activeIndex]) => preloadNearbyCovers(activeIndex),
  { immediate: true }
);

onMounted(async () => {
  await nextTick();
  resizeObserver = new ResizeObserver(() => {
    scheduleActiveUpdate();
  });

  const scroller = scrollerElement.value;
  if (scroller) {
    resizeObserver.observe(scroller);
  }

  for (const panel of panelElements.values()) {
    resizeObserver.observe(panel);
  }

  window.addEventListener('keydown', handleKeydown);
  document.addEventListener('fullscreenchange', handleFullscreenChange);
  if (props.activeReelId !== null) {
    scrollToReel(props.activeReelId);
  } else {
    scheduleActiveUpdate();
  }
});

onBeforeUnmount(() => {
  if (scrollFrame !== 0) {
    window.cancelAnimationFrame(scrollFrame);
    scrollFrame = 0;
  }
  if (previewFrame !== 0) {
    window.cancelAnimationFrame(previewFrame);
    previewFrame = 0;
  }
  cancelScrollAnimation();

  unlockNavigation();
  resizeObserver?.disconnect();
  resizeObserver = null;
  window.removeEventListener('keydown', handleKeydown);
  document.removeEventListener('fullscreenchange', handleFullscreenChange);
  window.removeEventListener('resize', handleFullscreenResize);
  window.clearTimeout(fullscreenFreezeTimer);
});

defineExpose({
  goToPrevious,
  goToNext,
  navigateByWheel,
  scrollToReel
});
</script>

<style scoped>
.reel-deck {
  position: relative;
  height: 100%;
  padding-block: var(--reel-deck-top-inset, 0px) var(--reel-deck-bottom-inset, 0px);
  overflow-y: auto;
  overscroll-behavior-y: contain;
  scroll-snap-type: y mandatory;
  scroll-padding-block: var(--reel-deck-top-inset, 0px) var(--reel-deck-bottom-inset, 0px);
  scroll-behavior: smooth;
  scrollbar-width: none;
}

.reel-deck::-webkit-scrollbar {
  display: none;
}

@media (max-width: 767.98px) {
  .reel-deck {
    /* Native touch scrolling handles snapping; a second smooth-scroll
       animation on mobile makes the page look like it zooms out and back. */
    scroll-behavior: auto;
    touch-action: pan-y;
    -webkit-overflow-scrolling: touch;
  }
}

.reel-deck__panel {
  display: grid;
  place-items: center;
  /* Square and landscape panels always occupy a full scrolling viewport.
     Only portrait panels on portrait desktop viewports may be shorter. */
  height: 100cqh;
  min-height: 100cqh;
  scroll-snap-align: start;
  scroll-snap-stop: always;
}

.reel-deck__panel + .reel-deck__panel {
  margin-block-start: var(--reel-deck-panel-gap, 0px);
}

/* The snap geometry belongs to each item and never changes when another Reel becomes active. */
@media (min-width: 768px) and (orientation: portrait) {
  .reel-deck__panel--portrait {
    --reel-portrait-panel-height: min(
      calc(88cqh - var(--reel-deck-top-inset, 1rem) - var(--reel-deck-panel-gap, 2rem)),
      calc(var(--reels-desktop-stage-width) / var(--reel-item-ratio))
    );
    height: var(--reel-portrait-panel-height);
    min-height: var(--reel-portrait-panel-height);
  }

  /* Give the last portrait Reel enough room to snap into view, without affecting earlier panels. */
  .reel-deck--tail-portrait {
    --reel-deck-bottom-inset: max(
      0px,
      calc(100cqh - var(--reel-deck-top-inset, 1rem) - min(
        calc(88cqh - var(--reel-deck-top-inset, 1rem) - var(--reel-deck-panel-gap, 2rem)),
        calc(var(--reels-desktop-stage-width) / var(--reel-last-ratio))
      ))
    );
  }
}

</style>
