/** @typedef {{ label: string, run: () => void }} ToastAction */

/** @type {{ id: string, message: string, tone: "info" | "error", action?: ToastAction }[]} */
export const toasts = $state([]);

/**
 * @param {string} message
 * @param {"info" | "error"} [tone]
 * @param {ToastAction} [action] a button in the toast, such as Undo
 */
export function showToast(message, tone = "info", action) {
  const id = Math.random().toString(36).slice(2);
  toasts.push({ id, message, tone, action });
  setTimeout(() => dismissToast(id), tone === "error" || action ? 6000 : 3600);
}

/** @param {string} id */
export function dismissToast(id) {
  const index = toasts.findIndex((t) => t.id === id);
  if (index !== -1) toasts.splice(index, 1);
}
