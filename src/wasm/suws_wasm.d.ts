/* tslint:disable */
/* eslint-disable */

export class DotField {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Computes all visible dot-matrix dots packed as
     * [x, y, radius, alpha, pink_mix] (5 floats per dot).
     * pink_mix = 0.0 -> pure black (#0F0F0F)
     * pink_mix = 1.0 -> vibrant rose-pink (#E11D48)
     */
    compute_frame(now_ms: number, _reduced_motion: boolean): Float32Array;
    constructor(width: number, height: number, gap: number);
    pulse(x: number, y: number, now_ms: number): void;
    resize(width: number, height: number): void;
    set_pointer(x: number, y: number, active: boolean): void;
}

/**
 * Fuzzy subsequence scorer for the Ctrl+K command palette.
 * Returns [score, idx0, idx1, ...] on match, or empty Vec on no match.
 */
export function fuzzy_match(text: string, query: string): Int32Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_dotfield_free: (a: number, b: number) => void;
    readonly dotfield_compute_frame: (a: number, b: number, c: number) => [number, number];
    readonly dotfield_new: (a: number, b: number, c: number) => number;
    readonly dotfield_pulse: (a: number, b: number, c: number, d: number) => void;
    readonly dotfield_resize: (a: number, b: number, c: number) => void;
    readonly dotfield_set_pointer: (a: number, b: number, c: number, d: number) => void;
    readonly fuzzy_match: (a: number, b: number, c: number, d: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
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
