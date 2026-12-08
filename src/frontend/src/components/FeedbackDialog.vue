<template>
  <v-dialog :model-value="modelValue" max-width="560" @update:model-value="emit('update:modelValue', $event)">
    <v-card>
      <v-card-title class="text-center">Suggest a feature or give feedback</v-card-title>
      <v-divider />
      <v-card-text>
        <v-textarea
          v-model="text"
          label="Your idea or feedback"
          rows="5"
          auto-grow
          autofocus
          counter
          :maxlength="MAX_LENGTH"
        />
        <div class="text-caption">Choose how to send it. Your text is carried over.</div>
      </v-card-text>
      <v-card-actions>
        <v-btn variant="text" @click="emit('update:modelValue', false)">Cancel</v-btn>
        <v-spacer />
        <v-btn prepend-icon="mdi-email-outline" variant="tonal" :disabled="!text.trim()" @click="send(mailUrl)">Email</v-btn>
        <v-btn prepend-icon="mdi-github" variant="flat" color="primary" :disabled="!text.trim()" @click="send(githubUrl)">GitHub</v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'

// Placeholder until a real address is chosen.
const FEEDBACK_EMAIL = 'Mail-Platzhalter'
const GITHUB_REPO = 'https://github.com/niklbird/cure_web'
// Mail apps often cut off longer mailto links.
const MAX_LENGTH = 2000
const SUBJECT = 'Feature suggestion / feedback'

defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ (e: 'update:modelValue', v: boolean): void }>()

const text = ref('')
const q = encodeURIComponent
const githubUrl = computed(() => `${GITHUB_REPO}/issues/new?title=${q(SUBJECT)}&body=${q(text.value)}`)
const mailUrl = computed(() => `mailto:${FEEDBACK_EMAIL}?subject=${q(SUBJECT)}&body=${q(text.value)}`)

function send(url: string) {
  // mailto: opens the mail app in place; GitHub opens in a new tab.
  if (url.startsWith('mailto:')) window.location.href = url
  else window.open(url, '_blank', 'noopener')
  text.value = ''
  emit('update:modelValue', false)
}
</script>
