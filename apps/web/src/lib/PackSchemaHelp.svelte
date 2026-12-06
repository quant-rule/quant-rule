<script lang="ts">
  /**
   * The pack-document schema help.
   *
   * A pack is a closed JSON envelope: the server rejects an unknown field,
   * hashes the canonical bytes of the whole envelope, and keeps lifecycle state
   * outside that hash. The payload is validated by kind.
   */
</script>

<details class="schema" data-testid="pack-schema-help" open>
  <summary>What a pack JSON document contains</summary>
  <div class="schema-body">
    <p class="small">
      A pack is one JSON object with this exact envelope. The server rejects an
      unknown field, computes the content id from the canonical bytes, and keeps
      lifecycle state outside the hash. An edit is a new pack, never a new
      version of the same bytes.
    </p>
    <div class="table-scroll">
      <table>
        <thead>
          <tr>
            <th>Field</th>
            <th>Required value</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="mono">schema</td>
            <td class="mono">quantrule.pack/v1</td>
          </tr>
          <tr>
            <td class="mono">kind</td>
            <td class="mono">strategy | portfolio | execution</td>
          </tr>
          <tr>
            <td class="mono">name</td>
            <td>A non-empty human name.</td>
          </tr>
          <tr>
            <td class="mono">version</td>
            <td>A non-empty human label; it is not the identity.</td>
          </tr>
          <tr>
            <td class="mono">owner</td>
            <td>A non-empty owner label; it is not an authorisation boundary.</td>
          </tr>
          <tr>
            <td class="mono">payload</td>
            <td>
              An object validated for the kind. A strategy payload names its
              <span class="mono">mode</span> (<span class="mono">signal</span> or
              <span class="mono">fold</span>), engine, execution timeframe,
              context timeframes, universe, risk, and entry/exit or event rules.
            </td>
          </tr>
        </tbody>
      </table>
    </div>
    <p class="muted xs">
      Freezing is a human decision backed by a Quant Validator record. Registering
      a document does not validate, freeze, or retire it.
    </p>
  </div>
</details>

<style>
  .schema {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
  }

  summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-sm);
  }

  .schema-body {
    display: grid;
    gap: var(--space-2);
    padding-top: var(--space-2);
  }
</style>
