<script lang="ts">
  import { COMMANDS, SECTIONS } from "./capabilities";
  import { COMMAND_HELP } from "./commandHelp.generated";

  function screen(section: string): string {
    return SECTIONS.find((item) => item.id === section)?.label ?? section;
  }

  function help(command: string) {
    return COMMAND_HELP[command] ?? { usage: command, options: [], output: "—" };
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Command reference</h2>
    <span class="badge">{COMMANDS.length} commands</span>
  </div>
  <p class="muted small">
    The command shell and this browser reach the same gateway contract. Each row
    names the usage, options, output, and the screen that reaches the use case
    here. Stable error codes are listed in the manual troubleshooting chapter.
  </p>
  <div class="scroll">
    <table data-testid="help-table">
      <thead>
        <tr><th>Command</th><th>Usage</th><th>Options</th><th>Output</th><th>Screen</th><th>Control</th></tr>
      </thead>
      <tbody>
        {#each COMMANDS as item (item.command)}
          {@const detail = help(item.command)}
          <tr>
            <td class="mono">{item.command}</td>
            <td class="mono usage">{detail.usage}</td>
            <td>{detail.options.length === 0 ? "—" : detail.options.join(", ")}</td>
            <td>{detail.output}</td>
            <td>{screen(item.section)}</td>
            <td>{item.control}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="muted small">
    Glossary and workflow topics are in the manual. The browser and shell show
    the same stable error code for the same invalid input.
  </p>
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .scroll {
    overflow-x: auto;
  }

  .usage {
    white-space: nowrap;
  }
</style>
