// Ctrl+C in the screenshot list copies the selection, or the capture on show, like the Copy button. Text comes first: typing,
// selected text (the OCR text layer, a message) and open dialogs, menus or popovers keep the browser's own copy. And what follows a
// copy.
import type { Settings } from "../settings/defaults";

export interface CopyKey {
  key: string;
  code: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

/** Ctrl+C (Cmd+C), without Alt or Shift; by the key's place too, for layouts whose C key types another letter. */
export function isCopyKey(e: CopyKey): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return false;
  return e.key === "c" || e.key === "C" || (e.code === "KeyC" && !/^[a-z]$/i.test(e.key));
}

export interface CopyContext {
  /** The top bar mode: only "screenshot" copies captures. */
  kind: string;
  /** The key went to the OCR text layer, which copies its own text. */
  inTextLayer: boolean;
  /** The text selected on the page, if any. */
  selectedText: string;
  /** A dialog, a menu or a popover is open. */
  overlayOpen: boolean;
}

/** Whether Ctrl+C copies captures here (else the key is left to the browser). */
export function copiesCaptures(c: CopyContext): boolean {
  return c.kind === "screenshot" && !c.inTextLayer && c.selectedText.trim() === "" && !c.overlayOpen;
}

/** Whether a successful copy puts the main window away to the tray: only when chosen, and only for screenshots. */
export function hidesAfterCopy(s: Pick<Settings, "hideAfterCopy" | "captureKind">): boolean {
  return s.hideAfterCopy && s.captureKind === "screenshot";
}
