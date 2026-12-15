<script setup lang="ts">
import gsap from 'gsap';
import { HoverCardContent, type HoverCardContentProps, HoverCardPortal } from 'reka-ui';
import { cn } from '@/lib/utils';

const props = withDefaults(
  defineProps<{
    side?: HoverCardContentProps['side'];
    sideOffset?: number;
    align?: HoverCardContentProps['align'];
    collisionPadding?: number;
    class?: string;
  }>(),
  {
    side: 'bottom',
    sideOffset: 8,
    align: 'center',
    collisionPadding: 12,
    class: undefined,
  },
);

function onEnter(el: Element, done: () => void) {
  gsap.fromTo(
    el,
    { opacity: 0, y: 4 },
    {
      opacity: 1,
      y: 0,
      duration: 0.2,
      ease: 'power2.out',
      clearProps: 'transform,opacity',
      onComplete: done,
    },
  );
}

function onLeave(el: Element, done: () => void) {
  gsap.to(el, {
    opacity: 0,
    y: 2,
    duration: 0.14,
    ease: 'power2.in',
    onComplete: done,
  });
}
</script>

<template>
  <HoverCardPortal>
    <Transition appear :css="false" @enter="onEnter" @leave="onLeave">
      <HoverCardContent
        :side="props.side"
        :side-offset="props.sideOffset"
        :align="props.align"
        :collision-padding="props.collisionPadding"
        :class="
          cn(
            'z-50 w-72 rounded-md border border-border bg-popover p-4 text-popover-foreground shadow-md outline-none',
            props.class,
          )
        "
      >
        <slot />
      </HoverCardContent>
    </Transition>
  </HoverCardPortal>
</template>
