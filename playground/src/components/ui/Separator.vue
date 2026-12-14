<script setup lang="ts">
import { Separator as RekaSeparator } from 'reka-ui';
import { cn } from '@/lib/utils';

const props = withDefaults(
  defineProps<{
    orientation?: 'horizontal' | 'vertical';
    class?: string;
  }>(),
  {
    orientation: 'horizontal',
    class: undefined,
  },
);
</script>

<template>
  <RekaSeparator
    :orientation="props.orientation"
    :class="
      cn(
        'shrink-0 bg-border',
        props.orientation === 'horizontal' ? 'h-px w-full' : 'h-full w-px',
        props.class,
      )
    "
  />
</template>
