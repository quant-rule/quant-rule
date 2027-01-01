<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import Tabs from "./Tabs.svelte";
  import { SECTIONS } from "./capabilities";
  import { CHART_DOCS, COLOR_LEGEND, METRIC_DOCS, PANEL_GUIDES, docsHref } from "./docs";
  import {
    COMMANDS,
    HELP_TOPICS,
    type CommandSpec,
    type OptionSpec,
  } from "./generated/contract";
  import { focusControl, navigateToBinding } from "./commandNavigation";
  import { navigate, route } from "./router.svelte";
  import { SCREEN_BINDINGS } from "./screens";

  interface GlossaryEntry {
    term: string;
    definition: string;
  }

  interface HelpGroup {
    family: string;
    commands: CommandSpec[];
  }

  const GLOSSARY: readonly GlossaryEntry[] = HELP_TOPICS.glossary.entries;

  const INTENTIONS: readonly { label: string; detail: string; command: string }[] = [
    { label: "Check data readiness", detail: "Datasets, timeframes, coverage and gaps", command: "inspect coverage" },
    { label: "Prepare a backtest", detail: "Config bundle, validation and submission", command: "run submit" },
    { label: "Diagnose one stage", detail: "Data → Model → Strategy → Portfolio", command: "stage list" },
    { label: "Compare two results", detail: "Published deltas, risk and assumptions", command: "run compare" },
    { label: "Inspect a trade or equity", detail: "Closed trades, costs and published equity", command: "run trades" },
    { label: "Pre-register and decide research", detail: "Preflight, coupled submit and human decision", command: "research decide" },
  ];

  function openIntention(commandName: string): void {
    const command = COMMANDS.find((item) => item.name === commandName);
    if (command === undefined) {
      return;
    }
    const binding = navigateToBinding(command.id);
    focusControl(binding.testId);
  }

  function screenLabel(section: string): string {
    return SECTIONS.find((item) => item.id === section)?.label ?? section;
  }

  function panelHref(id: string): string {
    return SECTIONS.some((item) => item.id === id) ? `#/${id}` : "#/runs";
  }

  function searchText(command: CommandSpec): string {
    const binding = SCREEN_BINDINGS[command.id];
    return [
      command.name,
      command.usage,
      command.summary,
      command.output,
      command.family,
      command.notes.join(" "),
      command.options.map((option) => option.name).join(" "),
      command.positionals.map((positional) => positional.name).join(" "),
      screenLabel(binding.section),
      binding.control,
      binding.component,
      binding.testId,
    ]
      .join(" ")
      .toLowerCase();
  }

  const SEARCH_INDEX = new Map(
    COMMANDS.map((command) => [command.id, searchText(command)]),
  );

  function optionText(option: OptionSpec): string {
    if (option.kind === "flag") {
      return `--${option.name} (flag)`;
    }
    const notes: string[] = [];
    if (option.required) notes.push("required");
    if (option.default !== null) {
      notes.push(`default ${option.default === "" ? '""' : option.default}`);
    }
    if (option.values.length > 0) notes.push(`values ${option.values.join("|")}`);
    if (option.min !== null || option.max !== null) {
      notes.push(`range ${option.min ?? "…"}..${option.max ?? "…"}`);
    }
    if (option.lookup !== null) notes.push(`lookup ${option.lookup}`);
    const suffix = notes.length === 0 ? "" : ` (${notes.join(", ")})`;
    return `--${option.name} <${option.type}>${suffix}`;
  }

  type HelpTab =
    | "commands"
    | "panels"
    | "metrics"
    | "charts"
    | "colors"
    | "glossary"
    | "workflows"
    | "layout"
    | "shortcuts";
  const tabs: readonly { id: HelpTab; label: string }[] = [
    { id: "commands", label: "Commands" },
    { id: "panels", label: "Panels" },
    { id: "metrics", label: "Metrics" },
    { id: "charts", label: "Charts" },
    { id: "colors", label: "Colours" },
    { id: "glossary", label: "Glossary" },
    { id: "workflows", label: "Workflows" },
    { id: "layout", label: "CLI layout" },
    { id: "shortcuts", label: "Shortcuts" },
  ];
  const initialTab = (route().query.get("tab") ?? "") as HelpTab;
  let tab = $state<HelpTab>(tabs.some((item) => item.id === initialTab) ? initialTab : "commands");
  $effect(() => {
    const fromUrl = (route().query.get("tab") ?? "") as HelpTab;
    const wanted = tabs.some((item) => item.id === fromUrl) ? fromUrl : "commands";
    if (wanted !== tab) {
      tab = wanted;
    }
  });
  let query = $state("");
  let guideQuery = $state("");
  const guide = $derived.by(() => {
    const needle = guideQuery.trim().toLowerCase();
    const hit = (...parts: string[]) =>
      needle === "" || parts.join(" ").toLowerCase().includes(needle);
    return {
      panels: PANEL_GUIDES.filter((panel) =>
        hit(panel.id, panel.group, panel.title, panel.purpose, panel.reading, panel.actions, panel.evidence),
      ),
      metrics: Object.entries(METRIC_DOCS).filter(([id, doc]) =>
        hit(
          id,
          doc.label,
          doc.section,
          doc.definition,
          doc.unit,
          doc.formula,
          doc.direction,
          doc.source,
          doc.availability,
        ),
      ),
      charts: CHART_DOCS.filter((chart) =>
        hit(
          chart.id,
          chart.title,
          chart.section,
          chart.definition,
          chart.how_to_read,
          chart.source,
          chart.unavailable_reason,
          chart.color_role,
        ),
      ),
      colors: COLOR_LEGEND.filter((role) =>
        hit(role.role, role.meaning, role.token, role.use_case, role.avoid, role.contrast),
      ),
      glossary: GLOSSARY.filter((entry) => hit(entry.term, entry.definition)),
      workflows: HELP_TOPICS.workflows.rows.filter((row) =>
        hit(row.intention, row.workflow, row.start),
      ),
    };
  });

  const groups = $derived.by<HelpGroup[]>(() => {
    const needle = query.trim().toLowerCase();
    const byFamily = new Map<string, CommandSpec[]>();
    for (const command of COMMANDS) {
      if (needle !== "" && !(SEARCH_INDEX.get(command.id) ?? "").includes(needle)) {
        continue;
      }
      const family = byFamily.get(command.family) ?? [];
      family.push(command);
      byFamily.set(command.family, family);
    }
    return [...byFamily.entries()].map(([family, commands]) => ({
      family,
      commands,
    }));
  });
  const matchCount = $derived(
    groups.reduce((count, group) => count + group.commands.length, 0),
  );

  function selectTab(id: string): void {
    tab = id as HelpTab;
    const next = new URLSearchParams(route().query);
    if (tab === "commands") next.delete("tab");
    else next.set("tab", tab);
    navigate("help", undefined, next);
  }
</script>

<section class="stack" data-testid="help">
  <div class="row">
    <div class="stack tight">
      <h2>Help</h2>
      <p class="muted small">
        The command shell and this browser reach the same generated contract. The
        reference is tabbed; search commands by name, usage, family, screen, or
        what they do, and search the guide by panel, metric, chart, colour, term,
        or workflow.
      </p>
    </div>
    <PanelGuide panel="help" />
    <span class="badge">{COMMANDS.length} commands</span>
    <span class="badge">{PANEL_GUIDES.length} panels</span>
    <span class="badge">{Object.keys(METRIC_DOCS).length} metrics</span>
    <span class="badge">{CHART_DOCS.length} charts</span>
  </div>

  <section class="card intentions" data-testid="help-intentions" aria-labelledby="help-intentions-title">
    <div class="row">
      <h3 id="help-intentions-title">Start by intention</h3>
      <span class="spacer"></span>
      <span class="muted small">Jump to the owning screen; the equivalent CLI command stays available.</span>
    </div>
    <div class="intention-grid">
      {#each INTENTIONS as item (item.label)}
        <button type="button" class="intention" onclick={() => openIntention(item.command)}>
          <strong>{item.label}</strong>
          <span class="muted small">{item.detail}</span>
          <span class="mono xs">quantrule {item.command}</span>
        </button>
      {/each}
    </div>
  </section>

  <Tabs {tabs} active={tab} onSelect={selectTab} panelPrefix="help" label="Help sections" />

  {#if tab !== "commands" && tab !== "shortcuts"}
    <div class="row search-row">
      <label class="search">
        <span class="visually-hidden">Search the panel, metric, chart, colour, glossary, and workflow guide</span>
        <input type="search" bind:value={guideQuery} placeholder="Search the guide…" spellcheck="false" data-testid="help-guide-search" />
      </label>
      <span class="badge" role="status" aria-live="polite">
        {guide.panels.length} panels · {guide.metrics.length} metrics · {guide.charts.length} charts · {guide.glossary.length} terms
      </span>
      {#if guideQuery.trim() !== ""}<button type="button" onclick={() => (guideQuery = "")}>Clear</button>{/if}
    </div>
  {/if}

  <div id={`help-${tab}`} role="tabpanel" aria-labelledby={`tab-${tab}`} class="stack">
    {#if tab === "commands"}
      <div class="row search-row">
        <label class="search">
          <span class="visually-hidden">Search commands</span>
          <input
            type="search"
            bind:value={query}
            placeholder="Search commands by name, family, screen, or what they do…"
            spellcheck="false"
            data-testid="help-search"
            aria-describedby="help-search-help"
          />
        </label>
        <span class="badge" role="status" aria-live="polite">{matchCount} of {COMMANDS.length} shown</span>
        {#if query.trim() !== ""}
          <button type="button" onclick={() => (query = "")}>Clear</button>
        {/if}
      </div>
      <p class="muted small" id="help-search-help">
        Press Cmd/Ctrl+K from any screen to open the command palette, then search
        the same names, usage, families, and screen labels.
      </p>

      {#if groups.length === 0}
        <div class="notice">
          No command matches “{query.trim()}”. Search the command name, its usage,
          its family, its screen label, or what it does.
        </div>
      {:else}
        <div class="scroll">
          <table data-testid="help-table">
            <thead>
              <tr><th>Command</th><th>Effect</th><th>Usage</th><th>Options</th><th>Output</th><th>Screen</th><th>Control</th></tr>
            </thead>
            {#each groups as group (group.family)}
              <tbody>
                <tr class="family-row">
                  <th colspan="7" scope="colgroup">
                    {group.family}
                    <span class="badge">{group.commands.length}</span>
                  </th>
                </tr>
                {#each group.commands as item (item.id)}
                  {@const binding = SCREEN_BINDINGS[item.id]}
                  <tr>
                    <td class="mono">{item.name}</td>
                    <td class="mono">{item.effect}</td>
                    <td class="mono usage">
                      {item.usage}
                      <small class="block">{item.example}</small>
                      <small class="block muted">related: {item.related.join(", ")}</small>
                    </td>
                    <td class="options">
                      {#each item.options as option (option.name)}
                        <span class="option mono">{optionText(option)}</span>
                      {:else}
                        <span class="muted">none</span>
                      {/each}
                    </td>
                    <td>{item.output}</td>
                    <td>
                      <a
                        href={`#/${binding.section}`}
                        title={`${binding.control} (${binding.testId})`}
                      >
                        {screenLabel(binding.section)}
                      </a>
                    </td>
                    <td class="muted small">
                      {binding.control}
                      <a
                        class="block"
                        href={docsHref(item.docs)}
                        target="_blank"
                        rel="noreferrer"
                        title="Open the manual in the repository"
                      >docs</a>
                    </td>
                  </tr>
                {/each}
              </tbody>
            {/each}
          </table>
        </div>
      {/if}
    {:else if tab === "panels"}
      <section class="card" data-testid="help-panels">
        <div class="row"><h3>{HELP_TOPICS.panels.title}</h3><span class="spacer"></span><span class="badge">{guide.panels.length} of {PANEL_GUIDES.length} panels</span></div>
        <p class="muted small">What each screen shows, how to read it, what its actions do, and whether it is a measurement or a presentation.</p>
        <div class="doc-grid">
          {#each guide.panels as panel (panel.id)}
            <article class="doc-card">
              <div class="row"><strong>{panel.title}</strong><span class="spacer"></span><span class="badge neutral">{panel.group}</span></div>
              <p class="small">{panel.purpose}</p>
              <p class="muted small"><strong>Read:</strong> {panel.reading}</p>
              <p class="muted small"><strong>Actions:</strong> {panel.actions}</p>
              <p class="muted small"><strong>Evidence:</strong> {panel.evidence}</p>
              <p class="muted small"><strong>Empty:</strong> {panel.empty_state}</p>
              <p class="muted small"><strong>Error:</strong> {panel.error_state}</p>
              <p class="muted small"><strong>Related:</strong> {panel.related.join(", ")}</p>
              <span class="mono xs">tests: {panel.test_ids.join(", ")}</span>
              <a href={panelHref(panel.id)}>Open {panel.title}</a>
            </article>
          {/each}
        </div>
      </section>
    {:else if tab === "metrics"}
      <section class="card" data-testid="help-metrics">
        <div class="row"><h3>{HELP_TOPICS.metrics.title}</h3><span class="spacer"></span><span class="badge">{guide.metrics.length} of {Object.keys(METRIC_DOCS).length} definitions</span></div>
        <p class="muted small">Every metric row in the Analysis tab is defined here: what it measures, its unit, and how to read its direction.</p>
        <div class="doc-grid">
          {#each guide.metrics as [id, doc] (id)}
            <article class="doc-card">
              <div class="row"><strong>{doc.label}</strong><span class="spacer"></span><span class="badge evaluation">{doc.section}</span></div>
              <span class="mono xs">{id} · {doc.unit} · {doc.direction} · {doc.source} · {doc.availability}</span>
              <p class="small">{doc.definition}</p>
              <p class="mono xs">{doc.formula}</p>
            </article>
          {/each}
        </div>
      </section>
    {:else if tab === "charts"}
      <section class="card" data-testid="help-charts">
        <div class="row"><h3>{HELP_TOPICS.charts.title}</h3><span class="spacer"></span><span class="badge">{guide.charts.length} of {CHART_DOCS.length} charts</span></div>
        <div class="doc-grid">
          {#each guide.charts as chart (chart.id)}
            <article class="doc-card"><div class="row"><strong>{chart.title}</strong><span class="spacer"></span><span class="badge info">{chart.section}</span></div><span class="mono xs">{chart.id} · {chart.color_role}</span><p class="small">{chart.definition}</p><p class="small"><strong>Read:</strong> {chart.how_to_read}</p><p class="muted small"><strong>Source:</strong> {chart.source}</p><p class="muted small"><strong>Unavailable:</strong> {chart.unavailable_reason}</p></article>
          {/each}
        </div>
      </section>
    {:else if tab === "colors"}
      <section class="card" data-testid="help-colors">
        <div class="row"><h3>{HELP_TOPICS.colors.title}</h3><span class="spacer"></span><span class="badge">{guide.colors.length} of {COLOR_LEGEND.length} roles</span></div>
        <p class="muted small">Every colour has one meaning. Text and glyphs carry the same information, so colour is never the only signal.</p>
        <div class="doc-grid">
          {#each guide.colors as role (role.role)}
            <article class="doc-card tone-{role.role}"><div class="row"><strong>{role.role}</strong><span class="spacer"></span><span class="mono xs">{role.token}</span></div><p class="small">{role.meaning}</p><p class="muted small"><strong>Use:</strong> {role.use_case}</p><p class="muted small"><strong>Avoid:</strong> {role.avoid}</p><p class="muted small"><strong>Contrast:</strong> {role.contrast}</p></article>
          {/each}
        </div>
      </section>
    {:else if tab === "glossary"}
      <section data-testid="help-glossary">
        <h3>{HELP_TOPICS.glossary.title}</h3>
        <dl class="glossary">
          {#each guide.glossary as entry (entry.term)}
            <dt>{entry.term}</dt>
            <dd>{entry.definition}</dd>
          {/each}
        </dl>
      </section>
    {:else if tab === "workflows"}
      <section data-testid="help-workflows">
        <h3>{HELP_TOPICS.workflows.title}</h3>
        <p class="muted small">{HELP_TOPICS.workflows.intro}</p>
        <table>
          <thead>
            <tr><th>Intention</th><th>Workflow</th><th>Start</th></tr>
          </thead>
          <tbody>
            {#each guide.workflows as row (row.intention)}
              <tr>
                <td>{row.intention}</td>
                <td>{row.workflow}</td>
                <td>{row.start}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </section>
    {:else if tab === "layout"}
      <section data-testid="help-layout">
        <h3>{HELP_TOPICS.layout.title}</h3>
        <p class="muted small">{HELP_TOPICS.layout.intro}</p>
        <table>
          <thead><tr><th>Element</th><th>Rule</th></tr></thead>
          <tbody>
            {#each HELP_TOPICS.layout.entries as entry (entry.label)}
              <tr><td class="mono">{entry.label}</td><td>{entry.value}</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="muted small">{HELP_TOPICS.layout.note}</p>
      </section>
    {:else if tab === "shortcuts"}
      <section data-testid="help-shortcuts">
        <h3>Keyboard shortcuts</h3>
        <dl class="shortcuts">
          <div class="shortcut">
            <dt>Cmd/Ctrl+K</dt>
            <dd>Open or close the command palette from any screen.</dd>
          </div>
          <div class="shortcut">
            <dt>↑ / ↓</dt>
            <dd>Move the palette cursor without leaving the search box.</dd>
          </div>
          <div class="shortcut">
            <dt>Enter</dt>
            <dd>Open the highlighted command's screen and focus its control when it is on the page.</dd>
          </div>
          <div class="shortcut">
            <dt>Esc</dt>
            <dd>Close the palette or the open dialog.</dd>
          </div>
          <div class="shortcut">
            <dt>?</dt>
            <dd>Open the guide for the current panel; every panel header also has a Guide button.</dd>
          </div>
          <div class="shortcut">
            <dt>Tab / Shift+Tab</dt>
            <dd>Stay inside the palette until it is closed, so focus never escapes to the page behind it.</dd>
          </div>
        </dl>
      </section>
    {/if}
  </div>
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .search-row {
    align-items: end;
  }

  .search {
    flex: 1 1 24rem;
    max-width: 40rem;
  }

  .usage {
    white-space: nowrap;
  }

  .options {
    min-width: 18rem;
  }

  .option {
    display: block;
    font-size: var(--text-xs);
    line-height: 1.5;
  }

  .family-row th {
    text-align: left;
    background: var(--surface-sunken);
    color: var(--text);
    font-size: var(--text-sm);
    letter-spacing: 0.02em;
  }

  .family-row .badge {
    margin-left: var(--space-2);
  }

  .glossary {
    display: grid;
    grid-template-columns: 12rem minmax(0, 1fr);
    gap: 0.25rem 0.8rem;
    margin: 0;
  }

  .glossary dt {
    color: var(--muted);
    font-family: var(--mono);
  }

  .glossary dd {
    margin: 0;
  }

  .shortcuts {
    display: grid;
    gap: var(--space-2);
    margin: 0;
  }

  .shortcut {
    display: grid;
    grid-template-columns: 12rem minmax(0, 1fr);
    gap: var(--space-3);
    border-bottom: 1px solid var(--line);
    padding: var(--space-1) 0;
  }

  .shortcut:last-child {
    border-bottom: 0;
  }

  .shortcut dt {
    color: var(--muted);
    font-family: var(--mono);
  }

  .shortcut dd {
    margin: 0;
  }
  .doc-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr)); gap: 0.65rem; margin-top: 0.65rem; }
  .doc-card { border: 1px solid var(--line); padding: 0.7rem; display: grid; gap: 0.35rem; align-content: start; }
  .doc-card.tone-positive { border-left: 3px solid var(--positive); }
  .doc-card.tone-negative { border-left: 3px solid var(--negative); }
  .doc-card.tone-caution { border-left: 3px solid var(--caution); }
  .doc-card.tone-info { border-left: 3px solid var(--info); }
  .doc-card.tone-cost { border-left: 3px solid var(--cost); }
  .doc-card.tone-evaluation { border-left: 3px solid var(--evaluation); }
  .doc-card.tone-neutral { border-left: 3px solid var(--line-strong); }
  .intentions { gap: var(--space-2); }
  .intention-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr));
    gap: var(--space-2);
  }
  .intention {
    display: grid;
    gap: 0.15rem;
    text-align: left;
    align-content: start;
    padding: var(--space-3);
    min-width: 0;
  }
  .intention strong { font-size: var(--text-sm); }
</style>
