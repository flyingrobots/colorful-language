<script setup lang="ts">
import { cn } from '@/lib/utils';

const props = defineProps<{ class?: string }>();
</script>

<template>
  <div :class="cn('flex items-center justify-between gap-3 p-5 pt-0', props.class)">
    <slot />
  </div>
</template>
