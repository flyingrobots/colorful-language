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
</script>

<template>
  <HoverCardPortal>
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
  </HoverCardPortal>
</template>
