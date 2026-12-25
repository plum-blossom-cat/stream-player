import { isAndroid, isTv } from "$lib";

/*
 * Phone layout: narrow screens that aren't a TV get the mobile UI (bottom link
 * bar, sheets, grouped lists) instead of the desktop page. Keyed on width so a
 * narrow desktop browser shows it too, which keeps it easy to work on.
 *
 * On Android the screen's short side decides instead of the current width.
 * The player turns the phone to landscape, and switching to the wide layout
 * there rebuilt the page underneath: closing the player lost your place in a
 * channel list and the open Library tab.
 */
const androidPhone =
  isAndroid && !isTv && typeof screen !== "undefined" && Math.min(screen.width, screen.height) <= 640;
const query = typeof window !== "undefined" ? window.matchMedia("(max-width: 640px)") : null;

export const viewport = $state({
  phone: isAndroid ? androidPhone : !!query?.matches,
  /** True while a text field has focus (the on-screen keyboard is likely up). */
  typing: false,
});

query?.addEventListener?.("change", (event) => {
  if (!isAndroid) viewport.phone = event.matches;
});

if (typeof document !== "undefined") {
  const isField = (el) =>
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLInputElement && !["range", "checkbox", "radio", "button", "submit", "file"].includes(el.type));
  // Leaving a field is applied a moment later. Right away it would move the link
  // bar from under the finger tapping its Play button, and it can fire while
  // Svelte is removing the field, when state must not change.
  let leaving;
  document.addEventListener("focusin", (e) => {
    clearTimeout(leaving);
    viewport.typing = isField(e.target);
  });
  document.addEventListener("focusout", () => {
    clearTimeout(leaving);
    leaving = setTimeout(() => (viewport.typing = false), 120);
  });
}

/**
 * Open bottom sheets, newest last. Android Back closes the newest first.
 * Deliberately not $state: sheets register from an effect, and reading the
 * array while changing it there made that effect re-run without end.
 */
export const sheets = { stack: /** @type {(() => void)[]} */ ([]) };

export function closeTopSheet() {
  const close = sheets.stack.at(-1);
  if (!close) return false;
  close();
  return true;
}
