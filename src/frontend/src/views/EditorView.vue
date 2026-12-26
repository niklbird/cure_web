<template>
  <v-overlay v-model="loading">
    <v-progress-circular indeterminate color="primary" />
  </v-overlay>

  <v-overlay v-model="load">
    <UploadCard @upload="load = false" @report-loaded="handleReportLoaded" />
  </v-overlay>

  <v-overlay v-model="showElementMenu">
    <ElementMenu :parent="parent" :node="activeNode" @close="showElementMenu = false" />
  </v-overlay>

  <v-snackbar v-model="errorSnackbar" color="error" location="bottom" :timeout="6000">
    {{ store.errorToast }}
    <template #actions><v-btn variant="text" @click="errorSnackbar = false">Close</v-btn></template>
  </v-snackbar>

  <v-overlay v-model="showKeyLoader">
    <KeyLoader :activeNode="activeNode" @close="showKeyLoader = false" />
  </v-overlay>

  <v-overlay v-model="showExtensionDialog">
    <ExtensionDialog @close="showExtensionDialog = false" @added="onNodeAdded"/>
  </v-overlay>

  <v-overlay v-model="showVerifyDialog">
    <VerifyDialog @close="showVerifyDialog = false" @reveal="revealCheckNode" />
  </v-overlay>

  <v-overlay v-model="showReports">
    <v-card
      :width="isMobile ? '95vw' : '70vw'"
      :height="isMobile ? '90vh' : '70vh'"
      class="d-flex flex-column"
    >
      <v-card-title class="text-center bg-primary">REPORTS</v-card-title>
      <v-card-text class="flex-grow-1 overflow-y-auto">
        <v-row no-gutters class="h-100">
          <v-col cols="12" md="2">
            <v-tabs
              v-model="reportTab"
              :direction="isMobile ? 'horizontal' : 'vertical'"
              class="h-100"
              show-arrows
            >
              <v-tab
                v-for="(report, idx) in reports"
                :key="`tab-${idx}`"
                :value="idx"
                class="text-capitalize"
              >
                {{ report.name.replace(/_/g, ' ') }}
              </v-tab>
            </v-tabs>
          </v-col>

          <v-col cols="12" md="10">
            <v-window v-model="reportTab" class="h-100">
              <v-window-item
                v-for="(report, idx) in reports"
                :key="`window-${idx}`"
                :value="idx"
                class="pa-4"
              >
                <div
                  v-for="(rp, i) in [...report.report].sort(
                    (a, b) => Number(b.crashed) - Number(a.crashed)
                  )"
                  :key="i"
                >
                  <h3>{{ rp.name }}</h3>
                  <br />
                  <span :class="{ crashed: rp.crashed }">
                    {{ rp.crashed ? 'Crash: True' : 'Crash: False' }}
                  </span>
                  <br />

                  <table
                    v-if="!rp.crashed && !isMobile"
                    class="table-bordered-centered"
                  >
                    <thead>
                      <tr>
                        <th>ASN</th>
                        <th>IP Prefix</th>
                        <th>Max Length</th>
                        <th>Trust Anchor</th>
                      </tr>
                    </thead>
                    <tbody>
                      <tr v-for="(vrp, i3) in rp.vrps.content" :key="i3">
                        <td>{{ vrp.asn }}</td>
                        <td>{{ vrp.ip.ip_s }}</td>
                        <td>{{ vrp.ip.max_len }}</td>
                        <td>ta</td>
                      </tr>
                    </tbody>
                  </table>

                  <div v-if="!rp.crashed && isMobile" class="mt-4">
                    <v-card
                      v-for="(vrp, i3) in rp.vrps.content"
                      :key="i3"
                      class="mb-3"
                      variant="outlined"
                    >
                      <v-card-text>
                        <div><strong>ASN:</strong> {{ vrp.asn }}</div>
                        <div><strong>IP Prefix:</strong> {{ vrp.ip.ip_s }}</div>
                        <div><strong>Max Length:</strong> {{ vrp.ip.max_len }}</div>
                        <div><strong>Trust Anchor:</strong> ta</div>
                      </v-card-text>
                    </v-card>
                  </div>

                  <span :class="{ crashed: rp.crashed }">
                    {{ rp.crashed ? 'Errors:' : 'Logs:' }}
                  </span>
                  <br />
                  <pre class="text-pre-wrap" :class="{ 'crashed-thin': rp.crashed }">{{
                    rp.errors
                  }}</pre>
                </div>
              </v-window-item>
            </v-window>
          </v-col>
        </v-row>
      </v-card-text>
      <v-divider />
      <v-card-actions class="pa-4">
        <v-spacer />
        <v-btn
          @click="downloadReport(reports[reportTab])"
          color="secondary"
          variant="tonal"
          :size="isMobile ? 'small' : 'default'"
        >
          <v-icon start>mdi-download</v-icon>
          Download Report
        </v-btn>
        <v-btn
          @click="loadTestCase(reports[reportTab].name, reports[reportTab].state)"
          color="primary"
          variant="tonal"
          :size="isMobile ? 'small' : 'default'"
        >
          Load Test Case
        </v-btn>
        <v-btn
          @click="showReports = false"
          color="grey"
          variant="tonal"
          :size="isMobile ? 'small' : 'default'"
        >
          Close
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-overlay>

  <!-- Share Dialog -->
  <v-dialog v-model="showShareDialog" max-width="600">
    <v-card>
      <v-card-title class="d-flex align-center">
        <v-icon start style="color: #1976D2">mdi-share-variant</v-icon>
        Share Link
      </v-card-title>
      <v-card-text>
        <p class="text-body-2 mb-3">
          Copy this link to share the current ASN.1 object:
        </p>
        <v-text-field
          v-model="shareUrl"
          readonly
          variant="outlined"
          density="compact"
          hide-details
          @focus="($event.target as HTMLInputElement)?.select()"
        >
          <template #append-inner>
            <v-btn icon="mdi-content-copy" size="small" variant="text" @click="copyShareUrl" />
          </template>
        </v-text-field>
        <v-alert v-if="shareUrlTooLong" type="warning" variant="tonal" density="compact" class="mt-3">
          The object is large, so the URL is quite long. Some browsers may not support URLs of this
          length.
        </v-alert>
        <v-alert v-if="copied" type="success" variant="tonal" density="compact" class="mt-3">
          Link copied to clipboard!
        </v-alert>
      </v-card-text>
      <v-card-actions>
        <v-spacer />
        <v-btn style="color: #1976D2" variant="tonal" @click="showShareDialog = false">Close</v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>

  <v-container fluid>
    <v-row v-if="store.tabs.length > 0">
      <v-col
        cols="12"
        sm="auto"
        v-if="store.tree.length > 0 && reachable && rpkiTypes.includes(objectType)"
      >
        <HelpTip :text="HELP.runTestCase" :block="isMobile">
          <v-btn color="primary" @click="runTestCase" :block="isMobile">
            RUN TEST CASE WITH CURE
          </v-btn>
        </HelpTip>
      </v-col>
      <v-col v-if="reports.length > 0" cols="12" sm="auto">
        <HelpTip :text="HELP.showReports" :block="isMobile">
          <v-btn color="primary" @click="showReports = true" :block="isMobile">SHOW REPORTS</v-btn>
        </HelpTip>
      </v-col>
      <v-spacer v-if="!isMobile" />
    </v-row>

    <v-row v-if="store.tabs.length > 0" id="tab-content">
      <v-col id="tabs" cols="12" class="pa-0">
        <div class="d-flex align-center">
          <HelpTip :text="HELP.newTab" class="flex-shrink-0">
            <v-btn
              icon
              variant="text"
              class="flex-shrink-0"
              @click="load = true"
            >
              <v-icon color="primary" size="30">mdi-plus</v-icon>
            </v-btn>
          </HelpTip>
          <v-tabs
            v-model="currentTab"
            direction="horizontal"
            show-arrows
            color="primary"
          >        
            <v-tab 
            v-for="tab in store.tabs" 
            :key="tab.id" 
            :value="tab.id"
            :id="`tab-${tab.id}`"
            >
              <div
                style="width: 100%; display: flex; justify-content: space-between; align-items: center;"
              >
                <div class="text-truncate">{{ tab.name }}</div>
                <v-btn
                  elevation="0"
                  icon
                  size="x-small"
                  @click.stop="store.tabRemoved(tab.id)"
                >
                  <v-icon>mdi-close</v-icon>
                  <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="bottom">
                    {{ HELP.closeTab }}
                  </v-tooltip>
                </v-btn>
              </div>
            </v-tab>
          </v-tabs>
        </div>
      </v-col>

      <v-col cols="12" md class="center-col">
        <div
          :style="{ position: 'absolute', left: `${menuX}px`, top: `${menuY}px` }"
          ref="activatorRef"
        >
          <MenuComponent :items="contextItems" />
        </div>

        <div class="tree-toolbar">

          <HelpTip :text="HELP.undo">
            <v-btn
              variant="text"
              size="small"
              :disabled="!store.canUndo"
              @click="store.undo()"
            >
              <v-icon color="primary" start size="18">mdi-undo</v-icon>
              Undo
            </v-btn>
          </HelpTip>

          <HelpTip :text="HELP.redo">
            <v-btn
              variant="text"
              size="small"
              :disabled="!store.canRedo"
              @click="store.redo()"
            >
              <v-icon color="primary" start size="18">mdi-redo</v-icon>
              Redo
            </v-btn>
          </HelpTip>

          <!-- Verification is available in both modes -->
          <HelpTip :text="HELP.verify">
            <v-btn
              variant="text"
              size="small"
              :disabled="store.tree.length === 0"
              @click="showVerifyDialog = true"
            >
              <v-icon color="primary" start size="18">mdi-shield-check-outline</v-icon>
              Verify
            </v-btn>
          </HelpTip>

          <!-- Simple shows a flat list, so expanding only applies to the Expert tree -->
          <HelpTip v-if="isExpert" :text="store.anyExpanded ? HELP.collapseAll : HELP.expandAll">
            <v-btn
              variant="text"
              size="small"
              :disabled="store.tree.length === 0"
              @click="store.setAll(!store.anyExpanded)"
            >
              <v-icon
                start
                color="primary"
                size="12"
                :style="{ transform: store.anyExpanded ? 'none' : 'rotate(180deg)' }"
              >
                mdi-triangle
              </v-icon>
              {{ store.anyExpanded ? 'Collapse All' : 'Expand All' }}
            </v-btn>
          </HelpTip>

          <!-- Expert-only tools, grouped in expandable menus -->
          <template v-if="isExpert">
            <v-menu>
              <template #activator="{ props: menuProps }">
                <HelpTip :text="HELP.tools">
                  <v-btn
                    variant="text"
                    size="small"
                    :disabled="store.tree.length === 0"
                    v-bind="menuProps"
                  >
                    <v-icon color="primary" start size="18">mdi-wrench-outline</v-icon>
                    Tools
                    <v-icon end size="16">mdi-menu-down</v-icon>
                  </v-btn>
                </HelpTip>
              </template>
              <v-list density="compact">
                <v-list-item @click="showKeyLoader = true">
                  <template #prepend><v-icon color="primary" size="18">mdi-key</v-icon></template>
                  <v-list-item-title class="text-body-2">Key Loader</v-list-item-title>
                  <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="end" max-width="280">
                    {{ HELP.keyLoader }}
                  </v-tooltip>
                </v-list-item>
                <v-list-item @click="showExtensionDialog = true">
                  <template #prepend><v-icon color="primary" size="18">mdi-puzzle-plus-outline</v-icon></template>
                  <v-list-item-title class="text-body-2">Add Extension</v-list-item-title>
                  <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="end" max-width="280">
                    {{ HELP.addExtension }}
                  </v-tooltip>
                </v-list-item>
              </v-list>
            </v-menu>

          </template>

          <v-spacer />

          <v-btn-toggle
            v-model="viewMode"
            mandatory
            density="compact"
            color="primary"
            variant="outlined"
            divided
            class="view-mode-switch"
          >
            <v-btn value="simple" size="small">
              <v-icon start size="16">mdi-account-outline</v-icon>
              Simple
              <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="bottom" max-width="280">
                {{ HELP.simpleMode }}
              </v-tooltip>
            </v-btn>
            <v-btn value="expert" size="small">
              <v-icon start size="16">mdi-tune-variant</v-icon>
              Expert
              <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="bottom" max-width="280">
                {{ HELP.expertMode }}
              </v-tooltip>
            </v-btn>
          </v-btn-toggle>
        </div>

        <div class="asn-tree-wrapper">
          <div
            class="asn-tree"
            ref="treeRef"
            @mouseover.capture="onTreeHover"
            @mouseleave="hideRowHelp(); hoveredRow = null"
            @mousedown.capture="hideRowHelp"
            @dragstart.capture="hideRowHelp"
          >
            <!-- One shared hover hint for all tree rows (a tooltip per row would mount one overlay per node). Capture listeners, because TreeNode stops mouseover/dragstart from bubbling. -->
            <v-tooltip
              v-if="hoveredRow"
              v-model="showRowHelp"
              :target="hoveredRow"
              :open-on-hover="false"
              location="top start"
              max-width="280"
            >
              {{ HELP.treeNode }}
            </v-tooltip>
            <FlatView
              v-if="store.tree.length > 0 && !isExpert"
              @rightclick="(x: number, y: number, id: number) => openMenu(x, y, id)"
              @edit="(id: number) => editNode(id)"
            />
            <TreeNodeComponent
              v-else-if="store.tree.length > 0"
              :node="findRoot()"
              @rightclick="(x: number, y: number, id: number) => openMenu(x, y, id)"
              @edit="(id: number) => editNode(id)"
            />
            <v-alert v-else-if="store.parseError" type="error" variant="tonal" class="ma-4">
              {{ store.parseError.message }}
            </v-alert>
            <p v-else class="text-h6 text-center pa-5">
              No ASN.1 data loaded. Please upload a file or select an example.
            </p>
          </div>
        </div>
      </v-col>

      <v-col cols="12" md="4" class="right-col">

        <div class="tree-toolbar">
          <v-menu>
            <template #activator="{ props: menuProps }">
              <HelpTip :text="HELP.export">
                <v-btn
                  variant="text"
                  size="small"
                  :disabled="store.tree.length === 0"
                  v-bind="menuProps"
                >
                  <v-icon color="primary" start size="18">mdi-download</v-icon>
                  Export
                </v-btn>
              </HelpTip>
            </template>
            <v-list density="compact">
              <v-list-item
                v-for="f in formats"
                :key="f"
                @click="download(f)"
              >
                <v-list-item-title class="text-body-2">{{ f.toUpperCase() }}</v-list-item-title>
                <v-tooltip activator="parent" :open-delay="HELP_DELAY_MS" location="end" max-width="280">
                  {{ HELP.exportFormat[f] }}
                </v-tooltip>
              </v-list-item>
            </v-list>
          </v-menu>

          <HelpTip :text="HELP.share">
            <v-btn
              variant="text"
              size="small"
              :disabled="store.tree.length === 0"
              @click="openShareDialog"
            >
              <v-icon color="primary" start size="18">mdi-share-variant</v-icon>
              Share
            </v-btn>
          </HelpTip>
        </div>

        <div class="byte-grid-container" ref="bytesRef">
          <div class="byte-grid" v-if="store.tree.length > 0">
            <span
              v-for="(byte, index) in flatBytes"
              :key="index"
              :class="[
                byte.type,
                highlightedNodeAndDescendants.has(byte.nodeId) ? 'highlighted' : '',
                lockedNodeAndDescendants.has(byte.nodeId) ? 'locked' : '',
                subHighlightedNodeAndDescendants.has(byte.nodeId) ? 'sub-highlighted' : ''
              ]"
              :data-node-id="byte.nodeId"
              @click.stop="onByteClick(byte.nodeId)"
              @mouseover.stop="store.elementHighlighted(byte.nodeId)"
              @mouseleave.stop="store.elementHighlighted(-1)"
            >
              {{ dec2hex(byte.value) }}
            </span>
          </div>
          <div class="byte-grid" v-else-if="store.parseError">
            <span v-for="(cell, i) in errorCells" :key="i" :class="{ 'error-byte': cell.bad }">{{ cell.c }}</span>
          </div>
        </div>
      </v-col>
    </v-row>

    <v-row v-if="store.tabs.length === 0">
      <UploadCard @report-loaded="handleReportLoaded" />
    </v-row>
  </v-container>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onBeforeUnmount, onUpdated, nextTick } from 'vue'
import { useDisplay } from 'vuetify'
import { useTabsStore } from '@/stores/tabs'
import axios from 'axios'

import TreeNodeComponent from '@/components/TreeNode.vue'
import FlatView from '@/components/FlatView.vue'
import UploadCard from '@/components/UploadCard.vue'
import ElementMenu from '@/components/ElementMenu.vue'
import MenuComponent from '@/components/MenuComponent.vue'
import KeyLoader from '@/components/KeyLoader.vue'
import ExtensionDialog from '@/components/ExtensionDialog.vue'
import VerifyDialog from '@/components/VerifyDialog.vue'
import HelpTip from '@/components/HelpTip.vue'
import { HELP, HELP_DELAY_MS } from '@/utils/help'

import type { Tab } from '@/stores/tabs'
import type { TreeNode, CureReport, ContextMenuItem } from '@/types/editor'
import { deriveTabName } from '@/utils/naming'


// ─── Setup ────────────────────────────────────────────────────────────────────

const { mobile: isMobile } = useDisplay()
const store = useTabsStore()

const PUBLIC_BACKEND = 'https://api.asn1.app/'
const LOCAL_BACKEND = 'http://localhost:21999/'

// ─── State ────────────────────────────────────────────────────────────────────

const menuX = ref(0)
const menuY = ref(0)
const parent = ref(0)
const activeNode = ref<TreeNode | null>(null)
const showElementMenu = ref(false)
const bytesTop = ref(0)
const backendUrl = ref(LOCAL_BACKEND)
const reachable = ref(false)
const load = ref(false)
const loading = ref(false)
const reports = ref<CureReport[]>([])
const showReports = ref(false)
const reportTab = ref(0)
// ─── View mode (Simple / Expert) ─────────────────────────────────────────────
// Simple: everyday tools only, flat list of values. Expert: advanced tools in
// grouped menus (Key Loader, Add Extension, ...) and full encoding details.

type ViewMode = 'simple' | 'expert'

// The page always opens in Simple mode
const viewMode = ref<ViewMode>('simple')
const isExpert = computed(() => viewMode.value === 'expert')
// Simple shows the values as a flat list (FlatView), Expert the full tree with tag & length bytes

watch(viewMode, mode => {
  if (mode === 'simple') {
    // Close dialogs for tools that only exist in Expert mode
    showKeyLoader.value = false
    showExtensionDialog.value = false
  }
})
const showShareDialog = ref(false)
const shareUrl = ref('')
const shareUrlTooLong = ref(false)
const copied = ref(false)
const showKeyLoader = ref(false)
const showExtensionDialog = ref(false)
const showVerifyDialog = ref(false)
const menuOpen = ref(false)

const activatorRef = ref<HTMLDivElement | null>(null)
const bytesRef = ref<HTMLDivElement | null>(null)
const treeRef = ref<HTMLDivElement | null>(null)

const formats = ['binary', 'base64', 'json', 'repository'] as const
type ExportFormat = (typeof formats)[number]

const rpkiTypes = ['roa', 'mft', 'crl', 'cer', 'asa', 'gbr']

// ─── Context menu ─────────────────────────────────────────────────────────────

const contextItems = computed<ContextMenuItem[]>(() => [
  {
    title: 'COPY ...',
    action: () => {},
    children: [
      { title: 'NODE', action: () => copy('node') },
      { title: 'CONTENT', action: () => copy('content') },
      { title: 'AS BASE64', action: () => copy('base64') },
      { title: 'AS HEX', action: () => copy('hex') }
    ]
  },
  { title: 'DUPLICATE NODE', action: () => duplicateNode(activeNode.value) },
  { title: 'DELETE NODE', action: () => deleteNode() },
  { title: 'EDIT NODE', action: () => { showElementMenu.value = true } },
  {
    title: 'ADD CHILD',
    action: () => {
      parent.value = activeNode.value?.id ?? 0
      activeNode.value = null
      showElementMenu.value = true
    }
  }
])

const errorSnackbar = computed({
  get: () => !!store.errorToast,
  set: (v: boolean) => { if (!v) store.errorToast = null }
})

const errorCells = computed(() => {
  const e = store.parseError
  if (!e) return []
  const cells = e.kind === 'parse'
    ? e.bytes!.map(dec2hex)
    : (e.text ?? '').match(/.{1,2}/gs) ?? []
  const start = Math.min(
    e.kind === 'parse' ? e.offset : Math.floor(e.offset / 2),
    Math.max(cells.length - 1, 0)
  )
  return cells.map((c, i) => ({ c, bad: i >= start }))
})

watch(() => store.parseError, async (e) => {
  if (!e) return
  await nextTick()
  bytesRef.value?.querySelector('.error-byte')?.scrollIntoView({ block: 'center' })
})

// ─── Computed ─────────────────────────────────────────────────────────────────

/*
async function revealInTree(id: number): Promise<void> {
  store.expandPathTo(id)

  const container = treeRef.value
  if (!container) return

  // Wait until the node is actually rendered (max ~10 frames)
  let el: HTMLElement | null = null
  for (let i = 0; i < 10 && !el; i++) {
    await nextTick()
    el = container.querySelector<HTMLElement>(`[data-tree-node-id="${id}"]`)
    if (!el) await new Promise(requestAnimationFrame)
  }
  if (!el) {
    console.warn('revealInTree: node element not found for id', id)
    return
  }

  const c = container.getBoundingClientRect()
  const r = el.getBoundingClientRect()
  const top = container.scrollTop + (r.top - c.top) - container.clientHeight / 2 + r.height / 2
  let left = container.scrollLeft
  if (r.left < c.left || r.right > c.right) left = container.scrollLeft + (r.left - c.left) - 16
  container.scrollTo({ top: Math.max(0, top), left: Math.max(0, left), behavior: 'smooth' })
}
  */

const objectType = computed(() => store.state?.infer_object_type() ?? '')

const currentTab = computed({
  get: () => store.currentTab,
  set: (value: string | null) => {
    if (value) store.tabSelected(value)
  }
})

interface FlatByte {
  value: number
  type: 'tag' | 'length' | 'content'
  nodeId: number
}

const flatBytes = computed<FlatByte[]>(() => {
  const bytes: FlatByte[] = []
  const root = findRoot()
  if (!root || root.id === -1) return bytes

  const traverse = (node: TreeNode) => {
    if (node.tag?.[2]) {
      for (const b of node.tag[2]) bytes.push({ value: b, type: 'tag', nodeId: node.id })
    }
    if (node.length?.[2]) {
      for (const b of node.length[2]) bytes.push({ value: b, type: 'length', nodeId: node.id })
    }
    if (node.content?.[3]) {
      for (const b of node.content[3]) bytes.push({ value: b, type: 'content', nodeId: node.id })
    }
    if (node.children) {
      for (const childId of node.children) {
        const childNode = store.getNodeFromId(childId)
        if (childNode) traverse(childNode)
      }
    }
  }

  traverse(root)
  return bytes
})

function collectSubtree(rootId: number): Set<number> {
  const set = new Set<number>()
  const queue = [rootId]
  while (queue.length) {
    const id = queue.shift()!
    if (set.has(id)) continue
    set.add(id)
    const node = store.getNodeFromId(id)
    if (node?.children) queue.push(...node.children)
  }
  return set
}

const highlightedNodeAndDescendants = computed<Set<number>>(() => {
  const id = store.highlighted
  if (id === null || id === undefined || id === -1) return new Set()
  return collectSubtree(id)
})

const lockedNodeAndDescendants = computed<Set<number>>(() => {
  return store.locked !== -1 ? collectSubtree(store.locked) : new Set()
})

const subHighlightedNodeAndDescendants = computed<Set<number>>(() => {
  if (store.locked === -1) return new Set()
  const id = store.highlighted
  if (id === -1 || id === store.locked) return new Set()
  if (!store.isDescendant(store.locked, id)) return new Set()
  return collectSubtree(id)
})

function toggleLock(id: number): void {
  store.elementLocked(store.locked === id ? -1 : id)
}

async function revealInTree(id: number): Promise<void> {
  store.expandPathTo(id)

  // Two ticks: the first renders the expanded ancestors, the second lets
  // TreeNode's onMounted auto-expand (nodes with <2 children) settle,
  // so the layout is stable before we measure.
  await nextTick()
  await nextTick()

  const container = treeRef.value
  if (!container) return
  const el = container.querySelector<HTMLElement>(`[data-tree-node-id="${id}"]`)
  if (!el) return

  const c = container.getBoundingClientRect()
  const r = el.getBoundingClientRect()

  // Vertical: center the node in the container
  const top =
    container.scrollTop + (r.top - c.top) - container.clientHeight / 2 + r.height / 2

  // Horizontal: only move if the node is not fully visible
  let left = container.scrollLeft
  if (r.left < c.left || r.right > c.right) {
    left = container.scrollLeft + (r.left - c.left) - 16
  }

  container.scrollTo({ top: Math.max(0, top), left: Math.max(0, left), behavior: 'smooth' })
}

function revealCheckNode(id: number): void {
  showVerifyDialog.value = false
  store.elementLocked(id)
  void revealInTree(id)
}

function onByteClick(id: number): void {
  const wasLocked = store.locked === id
  toggleLock(id)
  if (!wasLocked) void revealInTree(id)   // don't scroll when un-locking
}

// ─── Watchers ─────────────────────────────────────────────────────────────────

watch(
  [() => store.currentTab, () => store.tree, () => store.name, () => store.tabs.length],
  syncUrlWithState
)

watch(
  () => store.highlighted,
  (id) => {
    if (id === null || id === undefined || id === -1) return

    activeNode.value = store.getNodeFromId(id)

    if (!bytesRef.value) return
    const byteContainer = bytesRef.value
    const elements = byteContainer.querySelectorAll(
      `span[data-node-id="${id}"]`
    ) as NodeListOf<HTMLElement>

    if (elements.length === 0) return

    const firstElement = elements[0]
    const lastElement = elements[elements.length - 1]

    const containerRect = byteContainer.getBoundingClientRect()
    const firstRect = firstElement.getBoundingClientRect()
    const lastRect = lastElement.getBoundingClientRect()

    const isFullyVisible =
      firstRect.top >= containerRect.top &&
      lastRect.bottom <= containerRect.bottom

    if (isFullyVisible) return

    const containerHeight = byteContainer.clientHeight
    const rangeTop = firstElement.offsetTop
    const rangeBottom = lastElement.offsetTop + lastElement.clientHeight
    const rangeCenter = (rangeTop + rangeBottom) / 2

    const scrollTop = rangeCenter - containerHeight / 2

    byteContainer.scrollTo({ top: scrollTop, behavior: 'smooth' })
  }
)

// ─── Methods ──────────────────────────────────────────────────────────────────

function uint8ToBase64(uint8Array: Uint8Array | number[]): string {
  const base64Chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'
  let result = ''

  for (let i = 0; i < uint8Array.length; i += 3) {
    const byte1 = uint8Array[i]
    const byte2 = i + 1 < uint8Array.length ? uint8Array[i + 1] : 0
    const byte3 = i + 2 < uint8Array.length ? uint8Array[i + 2] : 0
    const triplet = (byte1 << 16) | (byte2 << 8) | byte3

    result += base64Chars[(triplet >> 18) & 0x3f]
    result += base64Chars[(triplet >> 12) & 0x3f]
    result += i + 1 < uint8Array.length ? base64Chars[(triplet >> 6) & 0x3f] : '='
    result += i + 2 < uint8Array.length ? base64Chars[triplet & 0x3f] : '='
  }

  return result
}

// ─── Share URL / URL sync ─────────────────────────────────────────────────────

function buildShareParams(): string {
  if (!store.state) return ''
  try {
    const urlSafeBase64 = store.state
      .export_base64()
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '')
    return `data=${urlSafeBase64}&name=${encodeURIComponent(store.name || 'Shared')}`
  } catch (e) {
    console.error('Error generating share params:', e)
    return ''
  }
}

function generateShareUrl(): string {
  const params = buildShareParams()
  if (!params) return ''
  return `${window.location.origin}${window.location.pathname}#${params}`
}

/** Reads shared data from the hash (new) or the query string (old share links). */
function readSharedParams(): URLSearchParams | null {
  const fromHash = new URLSearchParams(window.location.hash.replace(/^#/, ''))
  if (fromHash.get('data')) return fromHash

  const fromQuery = new URLSearchParams(window.location.search)
  if (fromQuery.get('data')) return fromQuery

  return null
}

function loadFromUrl(): boolean {
  const params = readSharedParams()
  const data = params?.get('data')
  if (!params || !data) return false

  // Don't re-import what is already open (e.g. back navigation, remount)
  const current = buildShareParams()
  if (current && current.startsWith(`data=${data}`)) return false

  try {
    let base64Data = data.replace(/-/g, '+').replace(/_/g, '/')
    const padding = base64Data.length % 4
    if (padding) base64Data += '='.repeat(4 - padding)

    // URLSearchParams.get() already decodes, so no decodeURIComponent needed
    const tabName = params.get('name') || 'Shared Object'
    store.addTab(tabName)

    store.stateSet({
      tab: store.currentTab,
      data: base64Data,
      type: 'base64'
    })
    if (!name) {
      const tabId = store.currentTab
      deriveTabName(store).then(n => { if (n && tabId) store.tabRenamed(n, tabId) })
    }

    // URL is intentionally NOT cleared anymore – syncUrlWithState keeps it up to date
    return true
  } catch (e: any) {
    console.error('Error loading data from URL:', e)
    alert('Failed to load the shared object: ' + (e.message ?? 'Unknown error'))
  }
  return false
}

let urlSyncTimer: ReturnType<typeof setTimeout> | null = null

function syncUrlWithState(): void {
  if (urlSyncTimer) clearTimeout(urlSyncTimer)

  urlSyncTimer = setTimeout(() => {
    let newUrl: string | null = null

    if (store.tabs.length === 0) {
      // No tabs at all -> clean URL
      newUrl = window.location.pathname
    } else if (store.tree.length > 0) {
      const params = buildShareParams()
      if (params) newUrl = `${window.location.pathname}#${params}`
    }
    // Tab with parse error / empty tree: leave the URL untouched,
    // so the user can still copy the link of the broken input.

    if (newUrl !== null) {
      // Pass history.state through so vue-router's state is preserved
      window.history.replaceState(window.history.state, '', newUrl)
    }
  }, 300)
}

function handleHashChange(): void {
  // Fires when someone pastes a different share link into the address bar
  // of an already open tab (replaceState itself does NOT trigger this event).
  loadFromUrl()
}

function openShareDialog(): void {
  shareUrl.value = generateShareUrl()
  shareUrlTooLong.value = shareUrl.value.length > 2000
  copied.value = false
  showShareDialog.value = true
}

async function copyShareUrl(): Promise<void> {
  try {
    await navigator.clipboard.writeText(shareUrl.value)
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 3000)
  } catch (e) {
    console.error('Failed to copy URL:', e)
  }
}

async function runTestCase(): Promise<void> {
  const z = store.state!.repositorify()
  const serialized = uint8ToBase64(z)

  try {
    const response = await axios.post(backendUrl.value + 'execute', serialized, {
      headers: { 'Content-Type': 'text/plain' }
    })
    showReports.value = true

    const report: CureReport = {
      name: store.name,
      state: store.state!.encode_store(),
      report: response.data.map(JSON.parse)
    }
    reports.value.push(report)
    reportTab.value = reports.value.length - 1
  } catch (error) {
    console.error('Error during test case execution:', error)
    alert('Error during test case execution. Please check the console for details.')
  }
}

function openMenu(x: number, y: number, id: number): void {
  menuX.value = x
  menuY.value = y
  activatorRef.value?.click()
  store.elementHighlighted(id)
  activeNode.value = store.getNodeFromId(id)
}

// Hover help for tree rows: shown after HELP_DELAY_MS on the row under the pointer
const hoveredRow = ref<HTMLElement | null>(null)
const showRowHelp = ref(false)
let rowHelpTimer: ReturnType<typeof setTimeout> | undefined

function onTreeHover(event: MouseEvent): void {
  const row = (event.target as HTMLElement).closest<HTMLElement>('.node-header')
  if (row === hoveredRow.value) return
  hideRowHelp()
  hoveredRow.value = row
  if (row && !store.isDragging) {
    rowHelpTimer = setTimeout(() => { showRowHelp.value = true }, HELP_DELAY_MS)
  }
}

function hideRowHelp(): void {
  clearTimeout(rowHelpTimer)
  showRowHelp.value = false
}

/** Double-click on a tree row: select the node and open the same "Edit Node" dialog as the context menu. */
function editNode(id: number): void {
  const node = store.getNodeFromId(id)
  if (!node) return
  hideRowHelp()
  store.elementLocked(id) // keep the row selected while its dialog is open
  activeNode.value = node
  showElementMenu.value = true
}

function dec2hex(i: number): string {
  return (i + 0x10000).toString(16).substr(-2).toUpperCase()
}

function copy(type: 'node' | 'content' | 'base64' | 'hex'): void {
  if (!activeNode.value) return

  if (type === 'node') {
    store.copiedCellSet(activeNode.value)
  } else if (type === 'hex') {
    const array = [
      ...activeNode.value.tag[2],
      ...activeNode.value.length[2],
      ...activeNode.value.content[3]
    ]
    navigator.clipboard.writeText(array.map(dec2hex).join(' '))
  } else if (type === 'base64') {
    const array = [
      ...activeNode.value.tag[2],
      ...activeNode.value.length[2],
      ...activeNode.value.content[3]
    ]
    navigator.clipboard.writeText(uint8ToBase64(array))
  } else if (type === 'content') {
    navigator.clipboard.writeText(activeNode.value.content[1])
  }
}

function duplicateNode(node: TreeNode | null): void {
  if (!node) return

  store.nodeAdded({
    tab: store.currentTab,
    tag: node.tag[0],
    content: node.content[2],
    parent: node.parent,
    label: node.label,
    index: store.getNodeFromId(node.parent).children.indexOf(node.id) + 1
  })
}

function onNodeAdded(id: number) {
  console.log('onNodeAdded', id, typeof store.expandPathTo) //debug log
  store.elementHighlighted(id)
  store.elementLocked(id)
  void revealInTree(id)   
}

function deleteNode(): void {
  if (!activeNode.value) return
  if (confirm('Are you sure you want to delete this node?')) {
    store.nodeRemoved({
      id: activeNode.value.id,
      tab: store.currentTab
    })
  }
}

function findRoot(): TreeNode {
  const candidates = store.tree.filter(node => node.id === node.parent)
  return candidates.length > 0 ? candidates[0] : ({ children: [], id: -1 } as any)
}

function download(format: ExportFormat): void {
  let content: Uint8Array | string | null = null
  let fileName = store.name
  let type = ''

  loading.value = true
  switch (format) {
    case 'binary':
      content = store.state!.export_bin()
      fileName += '.bin'
      type = 'application/octet-stream'
      break
    case 'base64':
      content = store.state!.export_base64()
      fileName += '.txt'
      type = 'text/plain'
      break
    case 'json':
      content = store.state!.encode_store()
      fileName += '.json'
      type = 'application/json'
      break
    case 'repository':
      content = store.state!.repositorify()
      fileName += '.tar.gz'
      type = 'application/x-gzip'
      break
  }

  const blob = new Blob([content as any], { type })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = fileName

  document.body.appendChild(link)
  link.click()

  loading.value = false
  document.body.removeChild(link)
  URL.revokeObjectURL(link.href)
}

function downloadReport(report: CureReport): void {
  const exportData = {
    version: '1.0',
    exportedAt: new Date().toISOString(),
    name: report.name,
    state: report.state,
    report: report.report
  }

  const content = JSON.stringify(exportData, null, 2)
  const fileName = `${report.name.replace(/[^a-zA-Z0-9_-]/g, '_')}_report.json`
  const blob = new Blob([content], { type: 'application/json' })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = fileName

  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(link.href)
}

function loadTestCase(name: string, storeData: string): void {
  store.addTab(name)
  store.stateSet({
    tab: store.currentTab,
    data: storeData,
    type: 'json'
  })
}

function handleReportLoaded(reportData: { name: string; state: string; report: any[] }): void {
  reports.value.push({
    name: reportData.name,
    state: reportData.state,
    report: reportData.report
  })
  reportTab.value = reports.value.length - 1
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.ctrlKey && event.key === 'z') store.undo()
  if (event.ctrlKey && event.key === 'y') store.redo()
  if (event.key === 'Escape') store.elementLocked(-1)
}

async function copyDER(): Promise<void> {
  if (flatBytes.value.length === 0) return
  const hex = flatBytes.value.map(b => dec2hex(b.value)).join(' ')
  await navigator.clipboard.writeText(hex)
}

// ─── Lifecycle ────────────────────────────────────────────────────────────────

// Check backend reachability before mount
async function probeBackend(): Promise<void> {
  try {
    await axios.get(LOCAL_BACKEND + 'probe')
    reachable.value = true
  } catch {
    console.log('No local backend detected at', LOCAL_BACKEND)
    try {
      await axios.get(PUBLIC_BACKEND + 'probe')
      backendUrl.value = PUBLIC_BACKEND
      reachable.value = true
    } catch {
      console.error('Backend not reachable at', backendUrl.value)
      reachable.value = false
    }
  }
}

onMounted(() => {
  document.title = 'Live ASN.1 Editor & Parser | DERP'
  window.addEventListener('keydown', handleKeydown)
  window.addEventListener('hashchange', handleHashChange)   // NEU
  probeBackend()

  nextTick(() => {
    const tryLoad = (attempts = 0) => {
      try {
        loadFromUrl()
      } catch (e) {
        if (attempts < 5) {
          console.log('WASM may not be ready, retrying...', attempts + 1)
          setTimeout(() => tryLoad(attempts + 1), 200)
        } else {
          console.error('Failed to load from URL after retries:', e)
        }
      }
    }
    setTimeout(() => tryLoad(), 100)
  })
})

onBeforeUnmount(() => {
  clearTimeout(rowHelpTimer)
  window.removeEventListener('keydown', handleKeydown)
  window.removeEventListener('hashchange', handleHashChange)   // NEU
  if (urlSyncTimer) clearTimeout(urlSyncTimer)                 // NEU
})

onUpdated(() => {
  if (bytesRef.value) {
    const containerRect = bytesRef.value.getBoundingClientRect()
    bytesTop.value = containerRect.top
  }
})
</script>

<style>
.tag {
  color: #7ebdc2;
}

.label {
  color: #e63946;
  font-weight: bold;
}

.length {
  color: #60a561;
}

.content {
  color: rgb(var(--v-theme-content));
  font-weight: bold;
}

.table-bordered-centered {
  border-collapse: collapse;
  width: 100%;
}

.table-bordered-centered th,
.table-bordered-centered td {
  border: 1px solid #000;
  text-align: center;
  vertical-align: middle;
  padding: 8px;
}

.crashed {
  color: red;
  font-weight: bold;
}

.crashed-thin {
  color: red;
}

.error-byte {
  color: #e63946;
  font-weight: bold;
  background: rgba(230, 57, 70, .15);
}

/* column spacing */

/* have center col take up all remaining space */
.center-col {
  overflow: scroll;
}

/* prevent right col with byte-grid from taking too little space on medium
  screens and too much space on wide screens */
@media (min-width: 960px) {
  .right-col {
    min-width: 26em;
    max-width: 32em;
  }
}

.byte-grid-container {
  height: 84vh;
  font-family: monospace;
  font-size: 1rem;
  padding: 6px;
  overflow: scroll;
  position: sticky;
  border: 1px solid #ccc;
  box-sizing: border-box;
}

.byte-grid {
  display: grid;
  grid-template-columns: repeat(16, minmax(min-content, 1fr));
}

.byte-grid > span {
  display: inline-block;
  text-align: center;
  padding: 0.01em;
  cursor: pointer;
  white-space: nowrap;
}

.byte-grid > span:nth-child(16n + 9) {
  padding-left: 0.65em;
}

.byte-grid-container:hover .copy-btn {  /* for copy button */
  opacity: 1;
  pointer-events: auto;
}

.highlighted {
  background-color:#fffbbc;
  font-weight: bold;
}

.locked {
  background-color: #ffee00;
  font-weight: bold;
}

.sub-highlighted {
  background-color: #ffc400;
  font-weight: bold;
}

@media (max-width: 960px) {
  .asn-tree,
  .byte-grid-container {
    height: 50vh;
  }
}

.asn-tree {
  font-family: monospace;
  overflow: scroll;
  width: 100%;
  height: 84vh;
  border: 1px solid #ccc;
}

.v-overlay {
  align-items: center;
  justify-content: center;
}

@media (max-width: 960px) {
  .asn-tree,
  .bytes {
    height: 50vh;
  }
}

.asn-tree-wrapper {
  position: relative;
}

.expand-toggle-btn {
  position: absolute;
  top: 4px;
  right: 4px;
  z-index: 2;
}

.tree-toolbar {
  display: flex;
  align-items: center;
  gap: 2px;
  flex-wrap: wrap;
  padding: 1px 8px 1px;
  border-top: 1px solid #ccc;
  margin-bottom: 1px;
}

.tree-toolbar .v-btn {
  text-transform: none;
}

.view-mode-switch {
  height: 28px !important;
  margin: 2px 0;
}
</style>
