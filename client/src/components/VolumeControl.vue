<template>
  <div
    class="volume-control"
    :class="{ 'volume-control--open': open }"
    @mouseenter="show"
    @mouseleave="hideSoon"
    @wheel.stop.prevent="handleWheel"
    @click.stop
    @pointerdown.stop
  >
    <Transition name="volume-fade">
      <div
        v-if="open"
        class="volume-control__popover"
        @click.stop
        @pointerdown.stop="startDrag"
      >
        <div
          ref="trackElement"
          class="volume-control__track"
          role="slider"
          tabindex="0"
          aria-orientation="vertical"
          :aria-label="t('media.volume')"
          :aria-valuemin="0"
          :aria-valuemax="100"
          :aria-valuenow="percent"
          @pointerdown.stop="startDrag"
          @keydown.up.prevent="step(0.05)"
          @keydown.right.prevent="step(0.05)"
          @keydown.down.prevent="step(-0.05)"
          @keydown.left.prevent="step(-0.05)"
          @keydown.home.prevent="appStore.setVideoVolume(1)"
          @keydown.end.prevent="appStore.setVideoVolume(0)"
        >
          <span class="volume-control__fill" />
          <span class="volume-control__thumb" />
        </div>
      </div>
    </Transition>
    <slot />
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import { useAppStore } from '../stores/app';

const appStore = useAppStore();
const { t } = useI18n();
const trackElement = ref<HTMLElement | null>(null);
const open = ref(false);
const dragging = ref(false);
let closeTimer: number | undefined;

const percent = computed(() => Math.round(appStore.videoVolume * 100));

function clearCloseTimer() {
  if (closeTimer === undefined) return;
  window.clearTimeout(closeTimer);
  closeTimer = undefined;
}

function show() {
  clearCloseTimer();
  open.value = true;
}

function hideSoon() {
  if (dragging.value) return;
  clearCloseTimer();
  // Let the pointer travel between the icon and the popover without flicker.
  closeTimer = window.setTimeout(() => {
    closeTimer = undefined;
    if (!dragging.value) open.value = false;
  }, 160);
}

function step(delta: number) {
  appStore.setVideoVolume(appStore.videoVolume + delta);
}

function handleWheel(event: WheelEvent) {
  show();
  // One mouse notch (~100px) changes the level by ~5%.
  const magnitude = Math.min(0.1, Math.max(0.02, Math.abs(event.deltaY) / 2000));
  step(event.deltaY < 0 ? magnitude : -magnitude);
}

function volumeFromPointer(event: PointerEvent) {
  const rect = trackElement.value?.getBoundingClientRect();
  if (!rect?.height) return;
  appStore.setVideoVolume(1 - (event.clientY - rect.top) / rect.height);
}

function handlePointerMove(event: PointerEvent) {
  volumeFromPointer(event);
}

function endDrag() {
  dragging.value = false;
  window.removeEventListener('pointermove', handlePointerMove);
  window.removeEventListener('pointerup', endDrag);
  window.removeEventListener('pointercancel', endDrag);
}

function startDrag(event: PointerEvent) {
  dragging.value = true;
  try {
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  } catch {
    // Pointer capture is best-effort; the window listeners still track it.
  }
  volumeFromPointer(event);
  window.addEventListener('pointermove', handlePointerMove);
  window.addEventListener('pointerup', endDrag);
  window.addEventListener('pointercancel', endDrag);
}

onBeforeUnmount(() => {
  clearCloseTimer();
  window.removeEventListener('pointermove', handlePointerMove);
  window.removeEventListener('pointerup', endDrag);
  window.removeEventListener('pointercancel', endDrag);
});
</script>

<style scoped>
.volume-control {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.volume-control__popover {
  position: absolute;
  bottom: calc(100% + 0.45rem);
  left: 50%;
  z-index: 5;
  display: grid;
  place-items: center;
  width: 1.7rem;
  padding: 0.6rem 0;
  border-radius: 999px;
  background: rgb(0 0 0 / 55%);
  box-shadow: 0 10px 24px rgb(0 0 0 / 28%);
  transform: translateX(-50%);
  cursor: pointer;
  touch-action: none;
}

.volume-control__track {
  position: relative;
  width: 0.3rem;
  height: 6rem;
  border-radius: 999px;
  background: rgb(255 255 255 / 26%);
  transition: width 0.16s cubic-bezier(0.25, 0.46, 0.45, 0.94);
}

.volume-control__popover:hover .volume-control__track,
.volume-control__track:focus-visible {
  width: 0.42rem;
}

.volume-control__fill {
  position: absolute;
  right: 0;
  bottom: 0;
  left: 0;
  height: v-bind('percent + "%"');
  border-radius: 999px;
  background: #fff;
}

.volume-control__thumb {
  position: absolute;
  bottom: v-bind('percent + "%"');
  left: 50%;
  width: 0.62rem;
  height: 0.62rem;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 2px 6px rgb(0 0 0 / 35%);
  opacity: 0;
  transform: translate(-50%, 50%);
  transition: opacity 0.16s ease;
}

.volume-control__popover:hover .volume-control__thumb,
.volume-control__track:focus-visible .volume-control__thumb {
  opacity: 1;
}

.volume-control__track:focus-visible {
  outline: 2px solid rgb(255 255 255 / 75%);
  outline-offset: 3px;
}

.volume-fade-enter-active,
.volume-fade-leave-active {
  transition:
    opacity 0.14s ease,
    transform 0.14s ease;
}

.volume-fade-enter-from,
.volume-fade-leave-to {
  opacity: 0;
  transform: translateX(-50%) translateY(0.25rem) scale(0.92);
}
</style>
