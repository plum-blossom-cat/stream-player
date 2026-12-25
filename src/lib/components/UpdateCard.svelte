<script>
  import { onMount } from "svelte";
  import { isAndroid } from "$lib";
  import Icon from "$lib/components/Icon.svelte";
  import { update, loadVersion, checkForUpdate, startUpdate, finishUpdate } from "$lib/update.svelte.js";

  /** @type {{ phone?: boolean }} */
  let { phone = false } = $props();

  onMount(loadVersion);

  const mb = (bytes) => `${(bytes / 1048576).toFixed(1)} MB`;
  const percent = $derived(update.size ? Math.min(100, Math.round((update.received / update.size) * 100)) : 0);
  const pending = $derived(["available", "downloading", "ready"].includes(update.status));

  const title = $derived(
    pending ? `Version ${update.version}` : update.current ? `Version ${update.current}` : "Stream Player"
  );
  const note = $derived(
    {
      idle: "New versions come from GitHub.",
      checking: "Checking GitHub…",
      current: "You have the latest version.",
      available: `You have ${update.current}.${update.inApp && update.size ? ` The download is ${mb(update.size)}.` : ""}`,
      downloading: `${mb(update.received)} of ${mb(update.size)}`,
      ready: isAndroid ? "Downloaded and verified. Android will ask you to confirm." : "Downloaded and verified. Restart to switch to it.",
      error: update.error,
    }[update.status]
  );
  const button = $derived(
    {
      idle: { text: "Check for updates", run: () => checkForUpdate() },
      checking: { text: "Checking…", run: () => {}, off: true },
      current: { text: "Check again", run: () => checkForUpdate() },
      available: { text: update.inApp ? "Update" : "Open release page", run: startUpdate, primary: true },
      downloading: { text: `Downloading ${percent}%`, run: () => {}, off: true },
      ready: { text: isAndroid ? "Install" : "Restart now", run: finishUpdate, primary: true },
      error: { text: "Try again", run: () => (update.version && update.version !== update.current ? startUpdate() : checkForUpdate()) },
    }[update.status]
  );
</script>

<div class="update" class:phone>
  <div class="line">
    {#if phone}<span class="m-tile" aria-hidden="true"><Icon name="upload" size={20} class="down" /></span>{/if}
    <div class="text" role="status">
      <p class="title num">{title}</p>
      <p class="note" class:bad={update.status === "error"}>{note}</p>
    </div>
    {#if !phone}
      <button class="btn" class:primary={button.primary} disabled={button.off} onclick={button.run}>{button.text}</button>
    {/if}
  </div>

  {#if update.status === "downloading"}
    <div class="bar" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent}>
      <span style:width="{percent}%"></span>
    </div>
  {/if}

  {#if update.status === "available" && update.notes}
    <div class="notes">{update.notes}</div>
  {/if}

  {#if phone}
    <button class="m-btn" class:primary={button.primary} disabled={button.off} onclick={button.run}>{button.text}</button>
  {/if}
</div>

<style>
  .update {
    padding: 16px 0;
    border-bottom: 1px solid var(--line);
  }

  .update.phone {
    padding: 12px;
    border-bottom: 0;
  }

  .line {
    display: flex;
    align-items: center;
  }

  .text {
    flex: 1;
    min-width: 0;
    padding-right: 24px;
  }

  .phone .text {
    margin-left: 14px;
    padding-right: 0;
  }

  .line :global(.down) {
    transform: rotate(180deg);
  }

  .title {
    font-weight: 560;
  }

  .phone .title {
    font-size: 16px;
    font-weight: 600;
  }

  .note {
    margin-top: 2px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.4;
  }

  .note.bad {
    color: var(--red-text);
  }

  .bar {
    height: 6px;
    margin-top: 14px;
    border-radius: 6px;
    background: var(--line-strong);
    overflow: hidden;
  }

  .bar span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width 200ms linear;
  }

  .notes {
    max-height: 220px;
    margin-top: 14px;
    padding: 12px 14px;
    overflow-y: auto;
    border-radius: var(--r-md);
    background: var(--sunken);
    border: 1px solid var(--line);
    color: var(--muted);
    font-size: 13px;
    line-height: 1.55;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }

  .phone .notes {
    border-radius: 12px;
  }

  .phone .m-btn {
    margin-top: 14px;
  }

  .phone .m-btn:disabled {
    color: var(--m-muted);
  }
</style>
