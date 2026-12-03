<template>
  <!--
    Wraps a tool so hovering it shows a short description after a delay.
    The wrapper element is the tooltip activator, so the hint also works
    when the wrapped button is disabled (disabled buttons ignore pointer events).
  -->
  <span class="help-tip" :class="{ 'help-tip--block': block }">
    <slot />
    <v-tooltip
      activator="parent"
      :open-delay="HELP_DELAY_MS"
      :location="location"
      max-width="280"
    >
      {{ text }}
    </v-tooltip>
  </span>
</template>

<script setup lang="ts">
import { HELP_DELAY_MS } from '@/utils/help'

withDefaults(
  defineProps<{
    text: string
    location?: 'top' | 'bottom' | 'start' | 'end'
    block?: boolean
  }>(),
  { location: 'bottom', block: false }
)
</script>

<style scoped>
.help-tip {
  display: inline-flex;
}
.help-tip--block {
  display: flex;
  width: 100%;
}
.help-tip--block > :deep(.v-btn) {
  flex: 1 1 auto;
}
</style>
