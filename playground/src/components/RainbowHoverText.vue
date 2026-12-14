<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import gsap from 'gsap';

const props = defineProps<{
  text: string;
}>();

const RAINBOW = [
  '#ff3b30',
  '#ff9500',
  '#ffd60a',
  '#34c759',
  '#00c7be',
  '#007aff',
  '#af52de',
  '#ff2d55',
];

const rootRef = ref<HTMLElement | null>(null);
const chars = computed(() => Array.from(props.text));
let activeTimeline: gsap.core.Timeline | null = null;

function getLetterSpans(): HTMLElement[] {
  if (!rootRef.value) return [];
  return Array.from(rootRef.value.querySelectorAll<HTMLElement>('[data-rainbow-char]'));
}

function startRainbow() {
  stopRainbow();
  const spans = getLetterSpans();
  if (spans.length === 0) return;

  const tl = gsap.timeline({ repeat: -1 });
  spans.forEach((span, idx) => {
    const offset = idx % RAINBOW.length;
    const sequence = [...RAINBOW.slice(offset), ...RAINBOW.slice(0, offset), RAINBOW[offset]];
    gsap.set(span, { color: sequence[0] });
    sequence.slice(1).forEach((color, stepIdx) => {
      tl.to(
        span,
        {
          color,
          duration: 0.18,
          ease: 'none',
        },
        stepIdx * 0.18,
      );
    });
  });
  activeTimeline = tl;
}

function stopRainbow() {
  if (activeTimeline) {
    activeTimeline.kill();
    activeTimeline = null;
  }
  const spans = getLetterSpans();
  if (spans.length > 0) {
    gsap.killTweensOf(spans);
    gsap.set(spans, { clearProps: 'color' });
  }
}

onMounted(() => {
  const triggerEl = rootRef.value?.closest('a, button') ?? rootRef.value;
  if (!triggerEl) return;
  triggerEl.addEventListener('mouseenter', startRainbow);
  triggerEl.addEventListener('mouseleave', stopRainbow);
  triggerEl.addEventListener('focusin', startRainbow);
  triggerEl.addEventListener('focusout', stopRainbow);
});

onBeforeUnmount(() => {
  stopRainbow();
  const triggerEl = rootRef.value?.closest('a, button') ?? rootRef.value;
  if (!triggerEl) return;
  triggerEl.removeEventListener('mouseenter', startRainbow);
  triggerEl.removeEventListener('mouseleave', stopRainbow);
  triggerEl.removeEventListener('focusin', startRainbow);
  triggerEl.removeEventListener('focusout', stopRainbow);
});
</script>

<template>
  <span ref="rootRef" class="inline">
    <span
      v-for="(ch, idx) in chars"
      :key="idx"
      data-rainbow-char
      class="inline"
    >{{ ch }}</span>
  </span>
</template>
