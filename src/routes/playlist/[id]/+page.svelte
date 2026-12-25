<script>
  import { untrack } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import Icon from "$lib/components/Icon.svelte";
  import { fetchText, hostOf } from "$lib";
  import { STORAGE_KEYS, getOpenedPlaylist, loadList } from "$lib/stream.js";
  import { parseM3U } from "$lib/m3uParser.js";
  import { openPlayer, player } from "$lib/player/player.svelte.js";
  import { showToast } from "$lib/toast.svelte.js";
  import { viewport } from "$lib/viewport.svelte.js";

  const PAGE_SIZE = 240;

  let playlist = $state(null);
  /** @type {any[]} */
  let channels = $state.raw([]); // lists can hold tens of thousands; nothing edits them
  let loading = $state(false);
  let loadError = $state("");
  let query = $state("");
  let group = $state("All");
  let limit = $state(PAGE_SIZE);
  let sentinel = $state();

  const groups = $derived.by(() => {
    const counts = new Map();
    for (const c of channels) counts.set(c.group || "Ungrouped", (counts.get(c.group || "Ungrouped") || 0) + 1);
    return [...counts.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  });

  // Each channel keeps its number from the original playlist order.
  const numbered = $derived(channels.map((c, i) => ({ ...c, number: i + 1 })));

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return numbered.filter((c) => {
      if (group !== "All" && (c.group || "Ungrouped") !== group) return false;
      if (!q) return true;
      return `${c.name} ${c.group} ${c.tvgId} ${c.number}`.toLowerCase().includes(q);
    });
  });

  const visible = $derived(filtered.slice(0, limit));

  async function loadSaved(id) {
    const saved = loadList(STORAGE_KEYS.playlists).find((p) => p.id === id);
    if (!saved) {
      showToast("That playlist isn't in your list any more.", "error");
      goto("/playlist");
      return;
    }
    playlist = saved;
    loading = true;
    loadError = "";
    try {
      channels = parseM3U(await fetchText(saved.url));
      if (!channels.length) loadError = "The playlist loaded but has no playable channels.";
    } catch (error) {
      loadError = `Couldn't load the playlist from ${hostOf(saved.url)}: ${error.message || error}`;
    } finally {
      loading = false;
    }
  }

  function loadFile() {
    const opened = getOpenedPlaylist();
    if (!Array.isArray(opened?.channels)) {
      showToast("Open the playlist file again from Playlists.", "error");
      goto("/playlist");
      return;
    }
    playlist = { id: opened.id, name: opened.name };
    channels = opened.channels;
  }

  function reload() {
    const id = page.params.id;
    group = "All";
    limit = PAGE_SIZE;
    if (id === "file") loadFile();
    else loadSaved(id);
  }

  $effect(() => {
    page.params.id;
    untrack(reload);
  });

  // Reset paging when the filter changes.
  $effect(() => {
    query;
    group;
    limit = PAGE_SIZE;
  });

  // Render more tiles as the end of the grid scrolls into view.
  $effect(() => {
    if (!sentinel) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries[0].isIntersecting && limit < filtered.length) limit += PAGE_SIZE;
      },
      { rootMargin: "600px" }
    );
    observer.observe(sentinel);
    return () => observer.disconnect();
  });

  function play(channel) {
    const queue = filtered.map((c) => ({
      title: c.name,
      subtitle: c.group,
      logo: c.logo,
      stream: c.stream,
    }));
    openPlayer(channel.stream, {
      title: channel.name,
      subtitle: channel.group,
      logo: channel.logo,
      queue,
      index: filtered.indexOf(channel),
    });
  }

  function initials(name) {
    return (
      name
        .replace(/[^\p{L}\p{N}\s]/gu, " ")
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((w) => w[0])
        .join("")
        .toUpperCase() || "?"
    );
  }
</script>

{#if viewport.phone}
<div class="m-screen ch">
  <header class="m-appbar">
    <a class="m-icon-btn back-btn" href="/playlist" aria-label="Back to playlists"><Icon name="arrow-left" size={22} /></a>
    <span class="m-spacer"></span>
    {#if playlist?.url}
      <button class="m-icon-btn" onclick={reload} disabled={loading} aria-label="Reload playlist">
        <Icon name="refresh" size={20} />
      </button>
    {/if}
  </header>

  <h1 class="m-title ch-title">{playlist?.name ?? "Playlist"}</h1>
  <p class="ch-sub">
    {#if loading}
      Loading channels…
    {:else if channels.length}
      <span class="num">{channels.length.toLocaleString()}</span> channels{playlist?.url ? ` from ${hostOf(playlist.url)}` : " from a file"}
    {/if}
  </p>

  {#if loadError}
    <div class="m-empty">
      <strong>{loadError}</strong>
      Open the link in a browser to check it, then tap reload.
    </div>
  {/if}

  {#if loading && !channels.length}
    <div class="ch-grid" aria-hidden="true">
      {#each { length: 8 } as _}<div class="ch-skeleton"><span class="ch-logo"></span><i></i></div>{/each}
    </div>
  {/if}

  {#if channels.length}
    <div class="ch-filters">
      <div class="ch-search">
        <Icon name="search" size={18} />
        <label for="channelQueryM" class="visually-hidden">Search channels</label>
        <input id="channelQueryM" bind:value={query} placeholder="Search {channels.length.toLocaleString()} channels" enterkeyhint="search" />
      </div>
      {#if groups.length > 1}
        <div class="ch-chips" role="group" aria-label="Filter by group">
          <button class="m-chip" class:on={group === "All"} aria-pressed={group === "All"} onclick={() => (group = "All")}>All</button>
          {#each groups as [name, count] (name)}
            <button class="m-chip" class:on={group === name} aria-pressed={group === name} onclick={() => (group = name)}>
              {name} <span class="chip-n num">{count}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    {#if filtered.length}
      <ul class="ch-grid">
        {#each visible as channel (channel.id)}
          <li>
            <button class="ch-tile" class:current={player.lastUrl === channel.stream.streamUrl} onclick={() => play(channel)}>
              <span class="ch-logo">
                {#if channel.logo}
                  <img src={channel.logo} alt="" loading="lazy" decoding="async" onerror={(e) => e.currentTarget.remove()} />
                {/if}
                <span class="ch-initials" aria-hidden="true">{initials(channel.name)}</span>
                <span class="ch-num num">{channel.number}</span>
                {#if channel.stream.drmScheme !== "none"}<span class="ch-drm">DRM</span>{/if}
              </span>
              <span class="ch-name">{channel.name}</span>
              {#if channel.group}<span class="ch-group">{channel.group}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
      {#if limit < filtered.length}
        <div bind:this={sentinel} class="more">Showing {visible.length} of {filtered.length}</div>
      {/if}
    {:else}
      <p class="ch-none">No channels match “{query}”{group !== "All" ? ` in ${group}` : ""}.</p>
    {/if}
  {/if}
</div>
{:else}
<div class="page wide">
  <a class="back" href="/playlist"><Icon name="arrow-left" size={16} />Playlists</a>

  <div class="page-head">
    <div class="head-text">
      <h1 class="display">{playlist?.name ?? "Playlist"}</h1>
      <p class="lede">
        {#if loading}
          Loading channels…
        {:else if channels.length}
          <span class="num">{channels.length.toLocaleString()}</span> channels in
          <span class="num">{groups.length}</span> group{groups.length === 1 ? "" : "s"}{playlist?.url ? ` from ${hostOf(playlist.url)}` : ", opened from a file"}.
        {:else if !loadError}
          No channels.
        {/if}
      </p>
    </div>
    {#if playlist?.url}
      <button class="btn" onclick={reload} disabled={loading}>
        <Icon name="refresh" size={16} />
        {loading ? "Loading…" : "Reload"}
      </button>
    {/if}
  </div>

  {#if loadError}
    <div class="empty">
      <strong>{loadError}</strong>
      Check the URL in a browser, or try Reload.
    </div>
  {/if}

  {#if channels.length}
    <div class="filters">
      <div class="search">
        <Icon name="search" size={16} />
        <label for="channelQuery" class="visually-hidden">Search channels</label>
        <input id="channelQuery" class="input" bind:value={query} placeholder="Search by name, group or number" />
      </div>
      {#if groups.length > 1}
        <div class="groups" role="group" aria-label="Filter by group">
          <button aria-pressed={group === "All"} onclick={() => (group = "All")}>
            All <span class="num">{channels.length}</span>
          </button>
          {#each groups as [name, count] (name)}
            <button aria-pressed={group === name} onclick={() => (group = name)}>
              {name} <span class="num">{count}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    {#if filtered.length}
      <ul class="grid">
        {#each visible as channel (channel.id)}
          <li>
            <button class="tile" class:current={player.lastUrl === channel.stream.streamUrl} onclick={() => play(channel)}>
              <span class="logo">
                {#if channel.logo}
                  <img src={channel.logo} alt="" loading="lazy" decoding="async" onerror={(e) => e.currentTarget.remove()} />
                {/if}
                <span class="initials" aria-hidden="true">{initials(channel.name)}</span>
              </span>
              <span class="info">
                <span class="name">{channel.name}</span>
                <span class="sub">
                  <span class="number num">{channel.number}</span>
                  <span class="group">{channel.group}</span>
                  {#if channel.stream.drmScheme !== "none"}<span class="drm">DRM</span>{/if}
                </span>
              </span>
              <span class="go" aria-hidden="true"><Icon name="play" size={14} /></span>
            </button>
          </li>
        {/each}
      </ul>
      {#if limit < filtered.length}
        <div bind:this={sentinel} class="more">Showing {visible.length} of {filtered.length}</div>
      {/if}
    {:else}
      <p class="none">No channels match “{query}”{group !== "All" ? ` in ${group}` : ""}.</p>
    {/if}
  {/if}
</div>
{/if}

<style>
  .wide {
    max-width: 1440px;
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 18px;
    color: var(--muted);
    text-decoration: none;
    font-size: 13.5px;
    font-weight: 540;
  }

  .back:hover {
    color: var(--ink);
  }

  .head-text {
    min-width: 0;
  }

  .head-text .display {
    overflow-wrap: anywhere;
  }

  .filters {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin: 0 calc(var(--gutter) * -1) 20px;
    padding: 14px var(--gutter);
    background: var(--bg);
    border-bottom: 1px solid var(--line);
  }

  .search {
    position: relative;
    max-width: 420px;
    color: var(--faint);
  }

  .search :global(svg) {
    position: absolute;
    left: 12px;
    top: 11px;
  }

  .search .input {
    padding-left: 36px;
  }

  .groups {
    display: flex;
    gap: 6px;
    overflow-x: auto;
    padding-bottom: 2px;
    scrollbar-width: none;
  }

  .groups button {
    flex: none;
    height: 28px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    font-weight: 540;
    white-space: nowrap;
  }

  .groups button:hover {
    color: var(--ink);
    border-color: var(--line-strong);
  }

  .groups button .num {
    margin-left: 4px;
    color: var(--faint);
  }

  .groups button[aria-pressed="true"] {
    background: var(--raised);
    border-color: var(--accent);
    color: var(--ink);
    font-weight: 600;
  }

  .groups button[aria-pressed="true"] .num {
    color: var(--accent-text);
  }

  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 8px;
  }

  .tile {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px 10px 10px;
    border-radius: var(--r-lg);
    border: 1px solid var(--line);
    background: var(--surface);
    text-align: left;
    transition: border-color 120ms ease, background-color 120ms ease;
  }

  .tile:hover {
    border-color: var(--line-strong);
    background: var(--raised);
  }

  .tile.current {
    border-color: var(--accent);
  }

  .logo {
    position: relative;
    width: 52px;
    height: 52px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-md);
    background: var(--sunken);
    border: 1px solid var(--line);
    overflow: hidden;
  }

  .logo img {
    position: absolute;
    inset: 6px;
    width: calc(100% - 12px);
    height: calc(100% - 12px);
    object-fit: contain;
    z-index: 1;
  }

  .initials {
    font-size: 15px;
    font-weight: 700;
    font-variation-settings: "wdth" 120;
    color: var(--faint);
  }

  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .name {
    font-weight: 580;
    line-height: 1.3;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .sub {
    display: flex;
    gap: 8px;
    font-size: 12.5px;
    color: var(--muted);
    min-width: 0;
  }

  .number {
    color: var(--faint);
    flex: none;
  }

  .group {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .drm {
    color: var(--accent-text);
    font-weight: 600;
    flex: none;
  }

  .go {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-md);
    background: var(--accent);
    color: var(--accent-ink);
    opacity: 0;
    transform: scale(0.85);
    transition: opacity 120ms ease, transform 120ms var(--ease-out);
  }

  .tile:hover .go,
  .tile:focus-visible .go {
    opacity: 1;
    transform: none;
  }

  .more {
    padding: 24px;
    text-align: center;
    color: var(--faint);
    font-size: 13px;
  }

  .none {
    padding: 24px 0;
    color: var(--muted);
  }

  /* ---------- Phone ---------- */
  .back-btn {
    margin-left: -10px;
    text-decoration: none;
  }

  .ch-title {
    margin-bottom: 4px;
    overflow-wrap: anywhere;
  }

  .ch-sub {
    margin: 0 0 14px;
    color: var(--m-muted);
    font-size: 14px;
  }

  .ch-filters {
    position: sticky;
    top: 0;
    z-index: 5;
    margin: 0 -16px 14px;
    padding: 8px 16px 10px;
    background: var(--bg);
  }

  .ch-search {
    position: relative;
    color: var(--m-muted);
  }

  .ch-search :global(svg) {
    position: absolute;
    left: 16px;
    top: 15px;
  }

  .ch-search input {
    width: 100%;
    height: 48px;
    padding: 0 16px 0 46px;
    border-radius: 999px;
    border: 1px solid var(--m-line);
    background: var(--m-raised);
    color: var(--m-ink);
    font-size: 16px;
    outline: none;
  }

  .ch-search input:focus {
    border-color: var(--accent);
  }

  .ch-chips {
    display: flex;
    gap: 8px;
    margin: 10px -16px 0;
    padding: 0 16px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .ch-chips::-webkit-scrollbar {
    display: none;
  }

  :global(.no-flex-gap) .chip-n {
    margin-left: 6px;
  }

  :global(.no-flex-gap) .ch-chips > * + * {
    margin-left: 8px;
  }

  .chip-n {
    margin-left: 2px;
    opacity: 0.55;
    font-size: 12px;
  }

  .ch-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px 12px;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .ch-tile {
    width: 100%;
    display: flex;
    flex-direction: column;
    padding: 0;
    border: 0;
    background: none;
    color: var(--m-ink);
    text-align: left;
    -webkit-tap-highlight-color: transparent;
  }

  .ch-logo {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    /* 16:10 in two columns; explicit because older WebViews lack aspect-ratio. */
    height: calc((100vw - 44px) / 2 * 0.625);
    margin-bottom: 8px;
    border-radius: 16px;
    border: 1px solid var(--m-line);
    background: var(--m-panel);
    overflow: hidden;
  }

  /* A phone on its side, or a wider window: more, smaller tiles. */
  @media (min-width: 600px) {
    .ch-grid {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
    .ch-logo {
      height: calc((100vw - 68px) / 4 * 0.625);
    }
  }

  .ch-skeleton {
    animation: ch-wait 1.2s ease-in-out infinite alternate;
  }

  .ch-skeleton .ch-logo {
    display: block;
  }

  .ch-skeleton i {
    display: block;
    width: 60%;
    height: 12px;
    border-radius: 6px;
    background: var(--m-raised);
  }

  @keyframes ch-wait {
    from {
      opacity: 0.45;
    }
  }

  .ch-tile:active .ch-logo {
    border-color: var(--accent);
  }

  .ch-tile.current .ch-logo {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  .ch-logo img {
    position: relative;
    z-index: 1;
    max-width: 70%;
    max-height: 62%;
    object-fit: contain;
  }

  .ch-initials {
    position: absolute;
    font-size: 26px;
    font-weight: 720;
    font-variation-settings: "wdth" 120;
    color: var(--m-muted);
  }

  .ch-num {
    position: absolute;
    z-index: 2;
    left: 8px;
    top: 8px;
    padding: 1px 6px;
    border-radius: 6px;
    background: rgb(0 0 0 / 0.55);
    color: #f2f2f3;
    font-size: 11px;
    font-weight: 640;
  }

  .ch-drm {
    position: absolute;
    z-index: 2;
    right: 8px;
    top: 8px;
    padding: 1px 6px;
    border-radius: 6px;
    background: rgb(255 210 63 / 0.18);
    color: var(--accent-text);
    font-size: 10.5px;
    font-weight: 720;
  }

  .ch-name {
    padding: 0 2px;
    font-size: 14.5px;
    font-weight: 620;
    line-height: 1.25;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .ch-group {
    margin-top: 2px;
    padding: 0 2px;
    color: var(--m-muted);
    font-size: 12.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ch-none {
    color: var(--m-muted);
  }
</style>
