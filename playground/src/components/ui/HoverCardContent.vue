<script setup lang="ts">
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
  const anim = el.animate([{ opacity: 0 }, { opacity: 1 }], {
    duration: 180,
    easing: 'cubic-bezier(0.25, 0.46, 0.45, 0.94)',
  });
  anim.onfinish = () => done();
  anim.oncancel = () => done();
}

function onLeave(el: Element, done: () => void) {
  const anim = el.animate([{ opacity: 1 }, { opacity: 0 }], {
    duration: 140,
    easing: 'cubic-bezier(0.55, 0.085, 0.68, 0.53)',
    fill: 'forwards',
  });
  anim.onfinish = () => done();
  anim.oncancel = () => done();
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
