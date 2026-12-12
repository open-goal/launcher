<script lang="ts">
  import { getFurthestGameMilestone } from "$lib/rpc/game";
  import jak2Background from "$assets/images/background-jak2.webp";
  import jak3Background from "$assets/images/background-jak3.webp";
  import jakxBackground from "$assets/images/background-jakx.webp";
  import coverArtPlaceholder from "$assets/images/mod-coverart-placeholder.webp";
  import { getLocalModThumbnailBase64 } from "$lib/rpc/features";
  import { appDataDir, join } from "@tauri-apps/api/path";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { exists } from "@tauri-apps/plugin-fs";
  import { route } from "../../router";
  import type { ModInfo } from "$lib/rpc/bindings/ModInfo.ts";
  import type { SupportedGame } from "$lib/rpc/bindings/SupportedGame";
  import { toSupportedGame } from "$lib/rpc/SupportedGame";
  import { getModInfo } from "$lib/rpc/ModInfo";
  import { searchParams } from "sv-router";
  import { config } from "/src/state/config.svelte";

  const gameParam = $derived(route.params.game_name);
  let activeGame: SupportedGame | undefined = $state(undefined);
  let loading = $state(false);
  let isInstalled = $derived(config?.games?.[activeGame!]?.isInstalled!);
  let bgVideo: string | null = $state(null);
  let jak1Background: string | undefined = $state(undefined);
  let modBackground: string | undefined = $state(undefined);
  const style = "absolute object-fill h-full w-full -z-10";

  $effect(() => {
    loading = true;
    let activeGameFromRoute = toSupportedGame(gameParam);
    // if we can't find it from the route, look at the query params
    if (!activeGameFromRoute && searchParams.has("activeGame")) {
      const param = searchParams.get("activeGame");
      if (param) {
        activeGameFromRoute = toSupportedGame(param.toString());
      }
    }

    if (!activeGameFromRoute) return;

    activeGame = activeGameFromRoute;
    if (route.params.mod_name && route.params.source_name) {
      getModInfo(
        activeGame,
        route.params.mod_name,
        route.params.source_name,
      ).then((modInfo) => {
        if (activeGame) {
          updateModBackground(activeGame, modInfo).then(() => {
            loading = false;
          });
        }
      });
    } else {
      updateBackground(activeGame);
    }
  });

  async function updateBackground(activeGame: SupportedGame): Promise<void> {
    const appDataDirPath = await appDataDir();
    const filePath = await join(
      appDataDirPath,
      "backgrounds",
      `${activeGame}.mp4`,
    );
    if (await exists(filePath)) {
      bgVideo = convertFileSrc(filePath);
    }

    // TODO - call this when the game is closed
    const milestoneImage = await getFurthestGameMilestone(activeGame);
    jak1Background = `/images/${activeGame}/${milestoneImage}.jpg`;
    loading = false;
  }

  async function updateModBackground(
    activeGame: SupportedGame,
    modInfo: ModInfo,
  ): Promise<void> {
    modBackground = "";
    if (modInfo.source === "_local") {
      const coverResult = await getLocalModThumbnailBase64(
        activeGame,
        modInfo.name,
      );
      modBackground = coverResult || coverArtPlaceholder;
      return;
    }

    modBackground = coverArtPlaceholder;
    if (modInfo?.coverArtUrl) {
      modBackground = modInfo.coverArtUrl;
    } else if (
      modInfo?.perGameConfig &&
      modInfo.perGameConfig[activeGame]?.coverArtUrl
    ) {
      modBackground = modInfo.perGameConfig[activeGame].coverArtUrl;
    }
  }
</script>

<!-- TODO: the three else if statements can go away once the milestone code is finished -->
{#if !loading}
  <!-- bottom right gradient -->
  <div
    class="pointer-events-none absolute inset-0 -z-9 bg-[radial-gradient(ellipse_at_bottom_right,rgba(0,0,0,0.9)_0%,rgba(0,0,0,0.58)_24%,rgba(0,0,0,0.28)_44%,rgba(0,0,0,0.08)_58%,rgba(0,0,0,0)_70%)]"
  ></div>
  {#if modBackground && route.pathname.includes("mods")}
    <!-- svelte-ignore a11y_missing_attribute -->
    <img class={style} src={modBackground} />
  {:else if activeGame === "jak1"}
    {#if bgVideo}
      <video
        class={style}
        class:grayscale={!isInstalled}
        src={bgVideo}
        autoplay
        muted
        loop
      ></video>
    {:else}
      <!-- svelte-ignore a11y_missing_attribute -->
      <img class={style} src={jak1Background} />
    {/if}
  {:else if activeGame === "jak2"}
    {#if bgVideo}
      <video
        class={style}
        class:grayscale={!isInstalled}
        src={bgVideo}
        autoplay
        muted
        loop
      ></video>
    {:else}
      <!-- svelte-ignore a11y_missing_attribute -->
      <img class={style} src={jak2Background} />
    {/if}
  {:else if activeGame === "jak3"}
    {#if bgVideo}
      <video
        class={style}
        class:grayscale={!isInstalled}
        src={bgVideo}
        autoplay
        muted
        loop
      ></video>
    {:else}
      <!-- svelte-ignore a11y_missing_attribute -->
      <img class={style} src={jak3Background} />
    {/if}
  {:else if activeGame === "jakx"}
    {#if bgVideo}
      <video
        class={style}
        class:grayscale={!isInstalled}
        src={bgVideo}
        autoplay
        muted
        loop
      ></video>
    {:else}
      <!-- svelte-ignore a11y_missing_attribute -->
      <img class={style} src={jakxBackground} />
    {/if}
  {/if}
{/if}
