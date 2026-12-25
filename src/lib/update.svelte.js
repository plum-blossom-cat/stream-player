import { isTauri, isAndroid, androidHost } from "$lib";
import { settings } from "$lib/settings.svelte.js";
import { player } from "$lib/player/player.svelte.js";
import { showToast } from "$lib/toast.svelte.js";

/*
 * App updates from GitHub releases. The checking, downloading and verifying
 * happens in Rust (src-tauri/src/updater.rs); this holds what the UI shows.
 */
export const update = $state({
  /** @type {"idle" | "checking" | "current" | "available" | "downloading" | "ready" | "error"} */
  status: "idle",
  current: "",
  version: "",
  notes: "",
  size: 0,
  received: 0,
  page: "",
  /** False when this system has to use the release page instead. */
  inApp: true,
  error: "",
});

/** Release notes are Markdown; show them as plain lines. */
function plainNotes(text) {
  return text
    .replace(/\r/g, "")
    .replace(/!\[[^\]]*\]\([^)]*\)/g, "")
    .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
    .replace(/^#+\s*/gm, "")
    .replace(/^\s*[-*]\s+/gm, "• ")
    .replace(/[*`]/g, "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

export async function loadVersion() {
  if (!isTauri || update.current) return;
  try {
    const { getVersion } = await import("@tauri-apps/api/app");
    update.current = await getVersion();
  } catch {}
}

/** @param {{ quiet?: boolean, onfound?: () => void }} [options] quiet: a check at launch, which keeps failures to itself */
export async function checkForUpdate({ quiet = false, onfound } = {}) {
  if (!isTauri || ["checking", "downloading", "ready"].includes(update.status)) return;
  update.status = "checking";
  update.error = "";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const info = await invoke("check_update");
    Object.assign(update, {
      current: info.current,
      version: info.version,
      notes: plainNotes(info.notes),
      size: info.size,
      page: info.page,
      inApp: info.inApp,
      received: 0,
      status: info.newer ? "available" : "current",
    });
    if (info.newer) onfound?.();
  } catch (error) {
    update.status = quiet ? "idle" : "error";
    update.error = quiet ? "" : String(error?.message || error);
  }
}

export async function startUpdate() {
  if (!update.inApp) {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(update.page).catch(() => showToast(`Open ${update.page} to get the update.`, "error"));
    return;
  }
  if (update.status === "downloading") return;
  update.status = "downloading";
  update.received = 0;
  update.error = "";
  try {
    const { invoke, Channel } = await import("@tauri-apps/api/core");
    const onProgress = new Channel();
    onProgress.onmessage = (bytes) => (update.received = bytes);
    await invoke("download_update", { onProgress });
    update.status = "ready";
    // Android asks before installing anyway. Don't cover a stream that's playing.
    if (isAndroid && !player.open) await finishUpdate();
    else if (player.open) showToast("The update is ready. Finish it in Settings.");
  } catch (error) {
    update.status = "error";
    update.error = String(error?.message || error);
  }
}

/** Windows: swap the exe and restart. Android: hand the APK to the system installer. */
export async function finishUpdate() {
  try {
    if (isAndroid) {
      if (!androidHost?.installUpdate?.()) throw new Error("Android couldn't open its installer. Get the APK from the release page.");
      return;
    }
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("apply_update");
  } catch (error) {
    update.status = "error";
    update.error = String(error?.message || error);
  }
}

/** Look for an update shortly after launch, unless that's turned off. @param {() => void} open shows Settings */
export function checkAtLaunch(open) {
  if (!isTauri || !settings.checkUpdates) return;
  setTimeout(
    () =>
      checkForUpdate({
        quiet: true,
        onfound: () => {
          if (!player.open) showToast(`Version ${update.version} is available.`, "info", { label: "See update", run: open });
        },
      }),
    3000
  );
}
