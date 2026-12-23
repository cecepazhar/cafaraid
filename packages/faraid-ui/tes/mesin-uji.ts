// The real engine, compiled to WebAssembly: the tests never use a pretend one.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { mesinWasm } from '../src/lib/mesin-wasm';
import * as wasm from '../wasm/draf/faraid_wasm.js';

wasm.initSync({ module: readFileSync(resolve(import.meta.dirname, '../wasm/draf/faraid_wasm_bg.wasm')) });
export const mesin = mesinWasm(wasm);
