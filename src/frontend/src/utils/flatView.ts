/**
 * Flat "Simple" view of an ASN.1 tree.
 *
 * Turns the tree into a list of section headings and "Label: value" fields:
 * - wrappers (SEQUENCE / SET / OCTET STRING / [n]) disappear, their label becomes a heading
 * - an OID followed by a value (e.g. a Name attribute) becomes one field "Common name: …"
 * - an AlgorithmIdentifier (OID + optional NULL) becomes one field with the algorithm name
 * - an extension (OID, [critical], OCTET STRING) becomes a heading named after the extension
 * - a SEQUENCE / SET holding only plain values is collapsed into one line "a, b, c"
 * - NULLs and empty values are hidden
 */
import type { TreeNode } from '@/types/editor'

export interface FlatHeading {
  kind: 'heading'
  key: string
  text: string
  id: number
}

export interface FlatField {
  kind: 'field'
  key: string
  label: string
  value: string
  /** Node that is highlighted in the hex view and opened by the edit dialog */
  id: number
  edited: boolean
}

export type FlatEntry = FlatHeading | FlatField

const TAG_BOOLEAN = 0x01
const TAG_OCTET_STRING = 0x04
const TAG_NULL = 0x05
const TAG_OID = 0x06
const TAG_UTCTIME = 0x17
const TAG_GENTIME = 0x18

/** Words that are shown in upper case */
const ACRONYMS = new Set([
  'as', 'asn', 'id', 'ip', 'ipv4', 'ipv6', 'v4', 'v6', 'uri', 'url', 'cn', 'crl', 'aia', 'sia',
  'afi', 'safi', 'oid', 'rpki', 'roa', 'mft', 'asa', 'aspa', 'gbr', 'ca', 'ee', 'rsa', 'ec',
  'sha1', 'sha256', 'sha384', 'sha512', 'der', 'ber', 'rrdp', 'tal', 'dn', 'rdn', 'utc'
])

/** Object-type prefixes of the parser's labels that add nothing to the reader ("certNotBefore" -> "Not before") */
const LABEL_PREFIXES = ['cert', 'roa', 'mft', 'aspa']

/** Nicer names for a few common CMS labels */
const NAMES: Record<string, string> = {
  eContentInfo: 'Encapsulated content',
  eContentType: 'Content type',
  eContentProfiled: 'Content',
  eContent: 'Content',
  certificateSet: 'Certificate',
  certificateSeq: 'Certificate',
}

/** Labels of pure structure nodes, never used as heading ("…Seq", "…Set", "…Sequence") */
const STRUCTURAL = /(Seq|Set|Sequence|String|Value|Values)(\.\d+)?$/

/** Generic OID name prefixes ("id-ad-caIssuers" -> "caIssuers") */
const OID_PREFIX = /^id-(?:[a-z]+-)?/

/** Split a camelCase / snake_case / kebab-case identifier into readable words. */
export function humanize(raw: string, stripPrefix = true): string {
  let s = raw.replace(/\.\d+$/, '')
  if (NAMES[s]) return NAMES[s]
  s = s.replace(OID_PREFIX, '')
  const words = s
    .replace(/_/g, ' ')
    .replace(/-/g, ' ')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .split(/\s+/)
    .filter(Boolean)
  if (stripPrefix && words.length > 1 && LABEL_PREFIXES.includes(words[0].toLowerCase())) {
    words.shift()
  }
  s = words
    .map((w, i) => {
      const lower = w.toLowerCase()
      if (ACRONYMS.has(lower)) return lower.toUpperCase()
      if (/^[A-Z0-9]{2,}$/.test(w)) return w // keep existing acronyms (e.g. "CN")
      return i === 0 ? lower.charAt(0).toUpperCase() + lower.slice(1) : lower
    })
    .join(' ')
  return s
}

/** "commonName (2.5.4.3)" -> "commonName"; returns null when the OID has no name. */
function oidName(node: TreeNode): string | null {
  const text = String(node.content?.[1] ?? '').trim()
  const m = text.match(/^(.*?)\s*\([\d.]+\)$/)
  if (m && m[1]) return m[1]
  return /^[\d.]+$/.test(text) ? null : text || null
}

/** Displayed value; OIDs show their name only when they have one */
function value(node: TreeNode): string {
  if (node.tag[0] === TAG_OID) return oidName(node) ?? String(node.content?.[1] ?? '').trim()
  return String(node.content?.[1] ?? '').trim()
}

function isLeaf(node: TreeNode): boolean {
  return !node.children || node.children.length === 0
}

function isHidden(node: TreeNode): boolean {
  return node.tag[0] === TAG_NULL || (isLeaf(node) && value(node) === '')
}

/** Shown label of a node: its own label, else its tag name (e.g. "INTEGER") */
function labelOf(node: TreeNode): string {
  if (node.label) {
    const text = humanize(node.label)
    // "Digest algorithm ID: SHA256" -> "Digest algorithm: SHA256"
    return node.tag[0] === TAG_OID ? text.replace(/ (ID|OID)$/, '') : text
  }
  const tagName = String(node.tag?.[1] ?? '').trim()
  if (/^\d+$/.test(tagName) || !tagName) return 'Value'
  return tagName.charAt(0) + tagName.slice(1).toLowerCase() // INTEGER -> Integer
}

interface Ref { text: string; id: number }

export function buildFlatView(tree: TreeNode[]): FlatEntry[] {
  if (tree.length === 0) return []
  const byId = new Map<number, TreeNode>(tree.map(n => [n.id, n]))
  const kids = (n: TreeNode) => (n.children ?? []).map(id => byId.get(id)).filter((c): c is TreeNode => !!c)
  const visibleKids = (n: TreeNode) => kids(n).filter(c => !isHidden(c))
  const root = tree.find(n => n.id === n.parent) ?? tree[0]

  const heading = (out: FlatEntry[], ref: Ref) => out.push({ kind: 'heading', key: `h${ref.id}`, text: ref.text, id: ref.id })
  const field = (out: FlatEntry[], label: string, val: string, node: TreeNode) =>
    out.push({ kind: 'field', key: `f${node.id}`, label, value: val, id: node.id, edited: !!node.edited })

  /** Follow single-child wrappers (SET { x }, OCTET STRING { x }) down to the node that carries data */
  const unwrap = (n: TreeNode): TreeNode => {
    let cur = n
    while (!isLeaf(cur)) {
      const visible = visibleKids(cur)
      if (visible.length !== 1) break
      cur = visible[0]
    }
    return cur
  }

  /** A label that can name a section ("Issuer", not "Issuer RDN set") */
  const sectionRef = (n: TreeNode): Ref | null =>
    n.label && !STRUCTURAL.test(n.label) ? { text: humanize(n.label), id: n.id } : null
  /** Any label, structural ones included, when nothing better is known */
  const anyRef = (n: TreeNode): Ref | null => (n.label ? { text: humanize(n.label), id: n.id } : null)

  const isTime = (n: TreeNode) => n.tag[0] === TAG_UTCTIME || n.tag[0] === TAG_GENTIME

  /**
   * Walk a node into `out`. `pending` is the section name inherited from single-child
   * wrappers above it; it is written as heading before the first entry inside.
   */
  /** Attribute (OID + value) or AlgorithmIdentifier (OID [+ NULL]): shown as one field */
  const isFieldLike = (n: TreeNode): boolean => {
    if (isLeaf(n)) return true
    const c = visibleKids(n)
    if (c[0]?.tag[0] !== TAG_OID) return false
    return c.length === 1 || (c.length === 2 && isLeaf(unwrap(c[1])))
  }

  /**
   * `allowAny`: structural labels ("…Seq") may name a section. Off below an extension,
   * whose name is already the heading.
   */
  function walk(node: TreeNode, out: FlatEntry[], pending: Ref | null = null, allowAny = true): void {
    if (isHidden(node)) return
    const flush = () => { if (pending) { heading(out, pending); pending = null } }

    if (isLeaf(node)) {
      flush()
      field(out, labelOf(node), value(node), node)
      return
    }

    const children = visibleKids(node)
    if (children.length === 0) return
    const first = children[0]
    const last = children[children.length - 1]

    // Extension: SEQUENCE { OID, [BOOLEAN critical], OCTET STRING }
    if (
      first.tag[0] === TAG_OID &&
      last.tag[0] === TAG_OCTET_STRING &&
      children.length <= 3 &&
      (children.length === 2 || children[1].tag[0] === TAG_BOOLEAN)
    ) {
      const name = node.label ? humanize(node.label.replace(/Ext(\.\d+)?$/, '')) : humanize(value(first), false)
      const critical = children.length === 3 && value(children[1]) === 'true'
      heading(out, { text: critical ? `${name} (critical)` : name, id: node.id })
      if (isLeaf(last)) field(out, 'Value', value(last), last)
      else kids(last).forEach(c => walk(c, out, null, false))
      return
    }

    if (first.tag[0] === TAG_OID) {
      // AlgorithmIdentifier: SEQUENCE { OID } (NULL parameters are hidden)
      if (children.length === 1) {
        flush()
        field(out, labelOf(node), value(first), first)
        return
      }
      // Attribute: SEQUENCE { OID, value } or SEQUENCE { OID, SET { value } }
      if (children.length === 2) {
        const target = unwrap(children[1])
        if (isLeaf(target)) {
          flush()
          const name = oidName(first)
          field(out, name ? humanize(name, false) : labelOf(target), value(target), target)
          return
        }
      }
    }

    // Single child: a wrapper. A plain value becomes a field, anything else passes the section name down
    if (children.length === 1) {
      const only = unwrap(children[0])
      if (isLeaf(only)) {
        flush()
        field(out, only.label ? labelOf(only) : labelOf(node), value(only), only)
        return
      }
      const name = sectionRef(node) ?? pending ?? (allowAny && !isFieldLike(only) ? anyRef(node) : null)
      walk(children[0], out, name, allowAny)
      return
    }

    // SEQUENCE / SET of plain values: one line (unlabelled values, or a time range like Validity)
    if (children.every(isLeaf) && children.every(c => c.tag[0] !== TAG_OID)) {
      const unlabelled = children.some(c => !c.label)
      const timeRange = children.length === 2 && children.every(isTime)
      if (unlabelled || timeRange) {
        flush()
        field(out, labelOf(node), children.map(value).join(timeRange ? ' – ' : ', '), node)
        return
      }
    }

    // Section: its own fields first, then its sub-sections. Fields after the last
    // sub-section stay at the end, under the section's heading again.
    const own = sectionRef(node) ?? pending ?? (allowAny ? anyRef(node) : null)
    pending = null
    const parts = children.map(c => {
      const buf: FlatEntry[] = []
      walk(c, buf, null, allowAny)
      return { buf, isSection: buf.some(e => e.kind === 'heading') }
    })
    const lastSection = parts.map(p => p.isSection).lastIndexOf(true)
    const lead = parts.filter((p, i) => !p.isSection && (lastSection < 0 || i < lastSection))
    const sections = parts.filter(p => p.isSection)
    const trail = parts.filter((p, i) => !p.isSection && lastSection >= 0 && i > lastSection)
    if (own) heading(out, own)
    lead.forEach(p => out.push(...p.buf))
    sections.forEach(p => out.push(...p.buf))
    if (trail.length) {
      if (own) out.push({ kind: 'heading', key: `h${own.id}-end`, text: own.text, id: own.id })
      trail.forEach(p => out.push(...p.buf))
    }
  }

  const all: FlatEntry[] = []
  walk(root, all)

  // Drop headings without a field before the next heading (pure wrappers), keep the most specific one
  const result = all.filter((e, i) => e.kind === 'field' || all[i + 1]?.kind === 'field')

  // "Signer info" › "Signer info version" -> "Version"
  let section = ''
  for (const e of result) {
    if (e.kind === 'heading') {
      section = e.text.replace(/ \(critical\)$/, '')
      continue
    }
    if (section && e.label.toLowerCase().startsWith(section.toLowerCase() + ' ')) {
      const rest = e.label.slice(section.length + 1)
      e.label = rest.charAt(0).toUpperCase() + rest.slice(1)
    }
  }
  return result
}
