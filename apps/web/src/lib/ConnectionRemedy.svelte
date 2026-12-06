<script lang="ts">
  /**
   * The next action for one connection state.
   *
   * A state word alone tells the reader that something is wrong but not what
   * to check. Every one of the seven connection states names its remedy here,
   * including the healthy state, so the screen never leaves the reader to
   * guess whether a refresh is enough.
   */
  import type { ConnectionState } from "./connection";
  import { jsonValue } from "./recordView";

  let {
    state,
    testId = "connection-remedy",
  }: { state: ConnectionState; testId?: string } = $props();

  const REMEDIES: Readonly<Record<ConnectionState, string>> = {
    unknown:
      "Select Refresh. If the state stays unknown, check that the gateway URL answers /version and that the browser can reach it.",
    connected:
      "No action needed: the gateway answers, its API version matches this build, and its generated client contract matches.",
    degraded:
      "Find the service reporting degraded or down in the health report. Restart that service or repair its dependency, then select Refresh.",
    mismatch:
      "The gateway speaks a different API version. Deploy the gateway image and this client from the same release, then reload.",
    contract_mismatch:
      "The gateway reports a different generated client contract. Rebuild this client from the gateway's commit, or deploy the matching gateway image.",
    unreachable:
      "Check that the gateway process is running and that the network path and reverse proxy reach it. The reconnect banner reports when the retry budget is spent.",
    unauthorized:
      "Enter a bearer token on the Connection screen, or open the Account screen and sign in when the gateway is in accounts mode.",
  };

  const remedy = $derived(REMEDIES[state]);
</script>

<p
  class="muted small"
  data-testid={testId}
  data-field="remedy"
  data-value={jsonValue(remedy)}
>
  <strong>Next step:</strong>
  {remedy}
</p>
