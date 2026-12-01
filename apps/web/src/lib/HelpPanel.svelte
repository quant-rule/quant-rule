<script lang="ts">
  import { SECTIONS } from "./capabilities";
  import { COMMANDS, HELP_TOPICS } from "./generated/contract";

  function screen(section: string): string {
    return SECTIONS.find((item) => item.id === section)?.label ?? section;
  }

  function options(index: number): string {
    const command = COMMANDS[index];
    if (command === undefined || command.options.length === 0) {
      return "—";
    }
    return command.options.map((option) => `--${option.name}`).join(", ");
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Command reference</h2>
    <span class="badge">{COMMANDS.length} commands</span>
  </div>
  <p class="muted small">
    The command shell and this browser reach the same generated contract. Each row
    names the usage, options, output, and the screen that reaches the use case
    here. Stable error codes are listed in the manual troubleshooting chapter.
  </p>
  <div class="scroll">
    <table data-testid="help-table">
      <thead>
        <tr><th>Command</th><th>Usage</th><th>Options</th><th>Output</th><th>Screen</th><th>Control</th></tr>
      </thead>
      <tbody>
        {#each COMMANDS as item, index (item.id)}
          <tr>
            <td class="mono">{item.name}</td>
            <td class="mono usage">{item.usage}</td>
            <td>{options(index)}</td>
            <td>{item.output}</td>
            <td>{screen(item.browser.section)}</td>
            <td>{item.browser.control}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  <section data-testid="help-glossary">
    <h3>{HELP_TOPICS.glossary.title}</h3>
    <dl>
      {#each HELP_TOPICS.glossary.entries as entry (entry.term)}
        <dt>{entry.term}</dt>
        <dd>{entry.definition}</dd>
      {/each}
    </dl>
  </section>

  <section data-testid="help-workflows">
    <h3>{HELP_TOPICS.workflows.title}</h3>
    <p class="muted small">{HELP_TOPICS.workflows.intro}</p>
    <table>
      <thead>
        <tr><th>Intention</th><th>Workflow</th><th>Start</th></tr>
      </thead>
      <tbody>
        {#each HELP_TOPICS.workflows.rows as row (row.intention)}
          <tr>
            <td>{row.intention}</td>
            <td>{row.workflow}</td>
            <td>{row.start}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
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

  dl {
    display: grid;
    grid-template-columns: 12rem minmax(0, 1fr);
    gap: 0.25rem 0.8rem;
    margin: 0;
  }

  dt {
    color: var(--muted);
    font-family: var(--mono);
  }

  dd {
    margin: 0;
  }
</style>
