<script setup lang="ts">
import { TabsRoot } from 'reka-ui';
import { cn } from '@/lib/utils';

const props = defineProps<{
  defaultValue?: string;
  modelValue?: string;
  class?: string;
}>();

const emit = defineEmits<{
  'update:modelValue': [value: string];
}>();
</script>

<template>
  <TabsRoot
    :default-value="props.defaultValue"
    :model-value="props.modelValue"
    :class="cn('flex flex-col gap-3', props.class)"
    @update:model-value="(val) => emit('update:modelValue', String(val))"
  >
    <slot />
  </TabsRoot>
</template>
