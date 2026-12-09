// One pool thread of the threaded browser engine: joins the engine worker's module and shared memory with its own
// stack and thread-local block, says it is up, then waits for the rayon thread the pool hands it and runs it, which
// never returns.

import type { ThreadStart } from './wasm';

interface ThreadExports {
  __stack_pointer: WebAssembly.Global;
  __wasm_init_tls(tls: number): void;
  fsc_thread_wait(): void;
}

const scope = self as unknown as { onmessage: ((e: MessageEvent<ThreadStart>) => void) | null; postMessage(m: unknown): void };

scope.onmessage = (e) => {
  scope.onmessage = null;
  const { module, memory, stackTop, tls } = e.data;
  const env = { memory, fsc_now_ms: (): number => performance.now(), fsc_log: (): void => undefined };
  WebAssembly.instantiate(module, { env }).then(
    (instance) => {
      const x = instance.exports as unknown as ThreadExports;
      x.__stack_pointer.value = stackTop;
      x.__wasm_init_tls(tls);
      scope.postMessage('up');
      x.fsc_thread_wait();
    },
    () => scope.postMessage('failed'),
  );
};
