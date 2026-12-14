<script setup lang="ts">
import { cn } from '@/lib/utils';

const props = defineProps<{ class?: string }>();
</script>

<template>
  <section
    :class="
      cn('rounded-xl border border-border bg-card text-card-foreground shadow-sm flex flex-col', props.class)
    "
  >
    <slot />
  </section>
</template>
