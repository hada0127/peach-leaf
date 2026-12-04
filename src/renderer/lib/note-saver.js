// 순서대로 저장하고 종료 시 마지막 편집까지 기다립니다.
/** @param {(content: string) => Promise<void>} write
 * @param {(error: unknown) => void} onError */
export function createNoteSaver(write, onError) {
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  /** @type {string | undefined} */
  let pending;
  let writing = Promise.resolve();

  function flush() {
    clearTimeout(timer);
    const next = writing.catch(() => {}).then(async () => {
      while (pending !== undefined) {
        const snapshot = pending;
        await write(snapshot);
        if (pending === snapshot) pending = undefined;
      }
    });
    writing = next;
    return next;
  }

  return {
    /** @param {string} content */
    schedule(content) {
      pending = content;
      clearTimeout(timer);
      timer = setTimeout(() => { flush().catch(onError); }, 500);
    },
    flush,
    async cancel() {
      clearTimeout(timer);
      pending = undefined;
      await writing.catch(() => {});
    },
  };
}
