<template>
  <div class="flat-view">
    <template v-for="entry in entries" :key="entry.key">
      <div v-if="entry.kind === 'heading'" class="flat-heading">{{ entry.text }}</div>
      <div
        v-else
        class="flat-field node-header"
        :data-tree-node-id="entry.id"
        :class="{
          modified: entry.edited,
          highlighted: shownHighlight === entry.id && store.locked !== entry.id,
          locked: store.locked === entry.id
        }"
        @mouseover="store.elementHighlighted(entry.id)"
        @mouseleave="store.elementHighlighted(-1)"
        @click="store.elementLocked(store.locked === entry.id ? -1 : entry.id)"
        @dblclick.stop="onDblClick($event, entry.id)"
        @contextmenu.prevent.stop="emit('rightclick', $event.clientX, $event.clientY, entry.id)"
      >
        <span class="flat-label">{{ entry.label }}:</span>
        <span class="flat-value">
          <template v-if="entry.value.length > MAX_LEN && !expanded.has(entry.key)">
            {{ entry.value.slice(0, HALF) }}<span class="flat-more" @click.stop="toggle(entry.key)">…</span>{{ entry.value.slice(-HALF) }}
          </template>
          <template v-else>
            {{ entry.value }}
            <span v-if="entry.value.length > MAX_LEN" class="flat-more" @click.stop="toggle(entry.key)">‹</span>
          </template>
        </span>
      </div>
    </template>
    <p v-if="entries.length === 0" class="text-medium-emphasis pa-2">
      No values to show. Switch to Expert for the full structure.
    </p>
  </div>
</template>

<script setup lang="ts">
/**
 * Simple view: the object's values as a flat list of "Label: value" lines,
 * grouped under section headings (see utils/flatView.ts).
 */
import { computed, reactive } from 'vue'
import { useTabsStore } from '@/stores/tabs'
import { buildFlatView } from '@/utils/flatView'

const store = useTabsStore()

const emit = defineEmits<{
  rightclick: [x: number, y: number, id: number]
  edit: [id: number]
}>()

const MAX_LEN = 64
const HALF = 28

const entries = computed(() => buildFlatView(store.tree))
const expanded = reactive(new Set<string>())

function toggle(key: string): void {
  if (expanded.has(key)) expanded.delete(key)
  else expanded.add(key)
}

/** Hovering bytes in the hex view highlights the line that shows them (or contains them). */
const shownHighlight = computed(() => {
  const shown = new Set(entries.value.filter(e => e.kind === 'field').map(e => e.id))
  let id = store.highlighted
  for (let i = 0; i < 64 && id >= 0; i++) {
    if (shown.has(id)) return id
    const node = store.tree.find(n => n.id === id)
    if (!node || node.parent === id) break
    id = node.parent
  }
  return -1
})

function onDblClick(event: MouseEvent, id: number): void {
  event.preventDefault()
  window.getSelection()?.removeAllRanges()
  emit('edit', id)
}
</script>

<style scoped>
.flat-view {
  padding: 4px 8px 12px;
}

.flat-heading {
  margin: 14px 0 4px;
  padding-bottom: 2px;
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: rgb(var(--v-theme-primary));
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.flat-heading:first-child {
  margin-top: 4px;
}

.flat-field {
  display: flex;
  gap: 8px;
  align-items: baseline;
  padding: 3px 6px;
  margin: 2px 0;
  border-radius: 4px;
  cursor: pointer;
  user-select: none;
}

.flat-label {
  flex: 0 0 auto;
  color: rgba(var(--v-theme-on-surface), var(--v-medium-emphasis-opacity));
}

.flat-value {
  min-width: 0;
  overflow-wrap: anywhere;
  font-weight: 600;
  color: rgb(var(--v-theme-on-surface));
}

.flat-more {
  padding: 0 3px;
  color: rgb(var(--v-theme-primary));
  cursor: pointer;
}

.flat-field:hover {
  background-color: rgba(255, 230, 0, 0.12);
}

.flat-field.modified {
  background-color: rgb(var(--v-theme-modified));
}

.flat-field.highlighted {
  background-color: rgba(255, 230, 0, 0.3);
}

.flat-field.locked {
  background-color: rgba(255, 230, 0, 0.55);
}
</style>
