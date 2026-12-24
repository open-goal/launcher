<script lang="ts">
  import { setHideBetaAlerts } from "$lib/rpc/config";
  import { Alert } from "flowbite-svelte";
  import { _ } from "svelte-i18n";
  let { activeGame } = $props();
</script>

<Alert
  rounded={false}
  class="bg-white dark:bg-slate-900 border-t-4 text-red-400"
  dismissable
  onclick={() => setHideBetaAlerts(true)}
>
  {#if activeGame === "jak3"}
    <span class="font-bold">{$_("gameControls_beta_headerA_jak3")}</span>
    <em>{$_("gameControls_beta_headerB")}</em>
  {:else}
    <span class="font-bold">{$_("gameControls_beta_headerA_jakx")}</span>
    <em>{$_("gameControls_beta_headerB_jakx")}</em>
  {/if}
  <ul>
    <li>
      {$_("gameControls_beta_issueTracker_linkPreText")}
      <a
        class="text-blue-600"
        href="https://github.com/open-goal/jak-project/issues?q=is%3Aissue+is%3Aopen+sort%3Aupdated-desc+label%3A{activeGame}"
        target="_blank"
        rel="noopener noreferrer"
        >{$_("gameControls_beta_issueTracker_linkText")}</a
      >
    </li>
    <li>
      {$_("gameControls_beta_bugReport_linkPreText")}
      <a
        class="text-blue-600"
        href="https://github.com/open-goal/jak-project/issues/new?template={activeGame}-bug-report.yml"
        target="_blank"
        rel="noopener noreferrer"
        >{$_("gameControls_beta_bugReport_linkText")}</a
      >
    </li>
  </ul>
</Alert>
