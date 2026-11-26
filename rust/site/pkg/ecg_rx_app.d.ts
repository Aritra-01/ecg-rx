/* tslint:disable */
/* eslint-disable */

export function baselineSeries(cond_id: string, lead: string, times: string): string;

/**
 * `baselineSeries` over the binary wire.
 */
export function baselineSeriesWire(len: number): number;

export function conditionIds(): string;

/**
 * `conditionIds` over the binary wire.
 */
export function conditionIdsWire(len: number): number;

export function leadIds(): string;

/**
 * `leadIds` over the binary wire.
 */
export function leadIdsWire(len: number): number;

export function morphology(cond_id: string): string;

/**
 * `morphology` over the binary wire.
 */
export function morphologyWire(len: number): number;

export function rhythm(cond_id: string): string;

/**
 * `rhythm` over the binary wire.
 */
export function rhythmWire(len: number): number;

export function rngValues(seed: string, count: string): string;

/**
 * `rngValues` over the binary wire.
 */
export function rngValuesWire(len: number): number;

/**
 * The address of an argument buffer of `len` bytes.
 */
export function rustAnythingWireIn(len: number): number;

/**
 * This module's memory, where `index.cjs` reads and writes the wire buffers.
 */
export function rustAnythingWireMemory(): any;

/**
 * The address of the last result.
 */
export function rustAnythingWireOut(): number;

export function sampleSeries(cond_id: string, lead: string, times: string): string;

/**
 * `sampleSeries` over the binary wire.
 */
export function sampleSeriesWire(len: number): number;

/**
 * Boots the lab the page asks for. A page with neither marker boots nothing,
 * which is what a test harness or a stray page should get.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly baselineSeries: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly baselineSeriesWire: (a: number) => [number, number, number];
    readonly conditionIds: () => [number, number, number, number];
    readonly conditionIdsWire: (a: number) => [number, number, number];
    readonly leadIds: () => [number, number, number, number];
    readonly leadIdsWire: (a: number) => [number, number, number];
    readonly morphology: (a: number, b: number) => [number, number, number, number];
    readonly morphologyWire: (a: number) => [number, number, number];
    readonly rhythm: (a: number, b: number) => [number, number, number, number];
    readonly rhythmWire: (a: number) => [number, number, number];
    readonly rngValues: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly rngValuesWire: (a: number) => [number, number, number];
    readonly rustAnythingWireIn: (a: number) => number;
    readonly rustAnythingWireMemory: () => any;
    readonly rustAnythingWireOut: () => number;
    readonly sampleSeries: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly sampleSeriesWire: (a: number) => [number, number, number];
    readonly start: () => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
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
