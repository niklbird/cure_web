/* tslint:disable */
/* eslint-disable */

export class RrdpEntry {
    free(): void;
    [Symbol.dispose](): void;
    constructor(uri: string, content: string);
    readonly content: string;
    readonly uri: string;
}

export class State {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Returns warnings about the content (one per line, empty if none), see `add_node`.
     */
    adapt_node_all(id: number, new_tag: number, new_length: number | null | undefined, new_content: string): string;
    /**
     * Returns warnings about the content (one per line, empty if none), see `add_node`.
     */
    adapt_node_content(id: number, new_content: string): string;
    adapt_node_label(id: number, new_label: string): void;
    adapt_node_length(id: number, new_length: number): void;
    adapt_node_tag(id: number, tag: number): void;
    add_der(parent: number, der: Uint8Array | number[], index?: number | null): number;
    /**
     * Returns warnings about the content (one per line, empty if none). The node is added
     * even when there are warnings; an error means the content could not be encoded at all.
     */
    add_node(typ: number, value: string, parent: number, label: string, child_position?: number | null): string;
    static analyze_input(data: string): string;
    drag_node(id: number, new_parent: number, child_index: number): void;
    encode_store(): string;
    export_base64(): string;
    export_bin(): Uint8Array;
    export_human_readable(): string;
    static from_stored(encoded: string): State;
    get_all_oids(): string;
    get_nodes(): string;
    infer_object_type(): string;
    static load_example(typ: string): State;
    constructor(data: string);
    remove_node(id: number): void;
    repositorify(): Uint8Array;
    /**
     * Verify the loaded object. `chain` holds certificates and CRLs, each entry PEM
     * (several blocks allowed), base64 or hex. `now_ms` is the reference time in ms since
     * the epoch. Returns the report as JSON; every check may reference a node id.
     */
    verify(chain: string[], now_ms: number): string;
}

export function install_panic_hook(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_rrdpentry_free: (a: number, b: number) => void;
    readonly __wbg_state_free: (a: number, b: number) => void;
    readonly install_panic_hook: () => void;
    readonly rrdpentry_content: (a: number) => [number, number];
    readonly rrdpentry_new: (a: number, b: number, c: number, d: number) => number;
    readonly rrdpentry_uri: (a: number) => [number, number];
    readonly state_adapt_node_all: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly state_adapt_node_content: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly state_adapt_node_label: (a: number, b: number, c: number, d: number) => [number, number];
    readonly state_adapt_node_length: (a: number, b: number, c: number) => [number, number];
    readonly state_adapt_node_tag: (a: number, b: number, c: number) => [number, number];
    readonly state_add_der: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly state_add_node: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number, number];
    readonly state_analyze_input: (a: number, b: number) => [number, number];
    readonly state_drag_node: (a: number, b: number, c: number, d: number) => [number, number];
    readonly state_encode_store: (a: number) => [number, number, number, number];
    readonly state_export_base64: (a: number) => [number, number];
    readonly state_export_bin: (a: number) => [number, number];
    readonly state_export_human_readable: (a: number) => [number, number];
    readonly state_from_stored: (a: number, b: number) => [number, number, number];
    readonly state_get_all_oids: (a: number) => [number, number];
    readonly state_get_nodes: (a: number) => [number, number];
    readonly state_infer_object_type: (a: number) => [number, number];
    readonly state_load_example: (a: number, b: number) => [number, number, number];
    readonly state_new: (a: number, b: number) => [number, number, number];
    readonly state_remove_node: (a: number, b: number) => [number, number];
    readonly state_repositorify: (a: number) => [number, number];
    readonly state_verify: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly main: (a: number, b: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
