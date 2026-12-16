import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { IconClose } from '../icons';

type P = { open: boolean; onClose: () => void; title: string; children?: ComponentChildren };
export function Sheet({ open, onClose, title, children }: P) {
  const ref = useRef<HTMLDialogElement>(null);
  const opener = useRef<Element | null>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) {
      opener.current = document.activeElement;
      d.showModal();
    } else if (!open && d.open) {
      d.close();
    }
  }, [open]);
  useEffect(() => () => {
    const d = ref.current;
    if (d?.open) {
      d.close();
      (opener.current as HTMLElement | null)?.focus?.();
    }
  }, []);
  const closed = () => {
    (opener.current as HTMLElement | null)?.focus?.();
    onClose();
  };
  return (
    <dialog
      ref={ref}
      class="sheet"
      aria-label={title}
      onClose={closed}
      onClick={(e) => { if (e.target === ref.current) ref.current?.close(); }}
    >
      {open && (
        <div class="sheet-in">
          <div class="handle" aria-hidden="true" />
          <div class="sheet-h">
            <h2>{title}</h2>
            <button type="button" class="iconbtn" aria-label="Close" title="Close" onClick={() => ref.current?.close()}><IconClose /></button>
          </div>
          {children}
        </div>
      )}
    </dialog>
  );
}
