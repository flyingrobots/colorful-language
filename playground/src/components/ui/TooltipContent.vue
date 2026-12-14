<script setup lang="ts">
import { TooltipContent, type TooltipContentProps, TooltipPortal } from 'reka-ui';
import { cn } from '@/lib/utils';

const props = withDefaults(
  defineProps<{
    side?: TooltipContentProps['side'];
    sideOffset?: number;
    align?: TooltipContentProps['align'];
    collisionPadding?: number;
    class?: string;
  }>(),
  {
    side: 'bottom',
    sideOffset: 6,
    align: 'center',
    collisionPadding: 12,
    class: undefined,
  },
);
</script>

<template>
  <TooltipPortal>
    <TooltipContent
      :side="props.side"
      :side-offset="props.sideOffset"
      :align="props.align"
      :collision-padding="props.collisionPadding"
      :class="
        cn(
          'z-50 overflow-hidden rounded-md border border-border bg-popover px-3 py-1.5 text-xs text-popover-foreground shadow-md',
          props.class,
        )
      "
    >
      <slot />
    </TooltipContent>
  </TooltipPortal>
</template>
