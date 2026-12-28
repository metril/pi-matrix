/** A value being picked by quick taps: `value()` shows at once and one write follows once they pause. */
export function pending<T>(write: (v: T) => Promise<unknown>, changed: () => void, ms = 400) {
  let v: T | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let sending = 0;
  const send = () => {
    timer = undefined;
    sending++;
    void write(v!).finally(() => { if (!--sending && timer === undefined) { v = undefined; changed(); } });
  };
  /** Drops the waiting write and returns its value, for a caller that saves it itself. */
  const take = () => {
    const waiting = timer === undefined ? undefined : v;
    if (timer !== undefined) { clearTimeout(timer); timer = undefined; v = undefined; }
    return waiting;
  };
  return {
    value: () => v,
    take,
    set(next: T) { v = next; clearTimeout(timer); timer = setTimeout(send, ms); changed(); },
    /** Writes a waiting value now (leaving the screen). */
    flush() { if (timer !== undefined) { clearTimeout(timer); send(); } },
  };
}
