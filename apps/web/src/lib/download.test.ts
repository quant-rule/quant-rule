import { afterEach, describe, expect, it } from "bun:test";
import { saveDownload, saveUrl } from "./download";

const originalDocument = globalThis.document;
const originalCreate = URL.createObjectURL;
const originalRevoke = URL.revokeObjectURL;

interface FakeAnchor {
  href: string;
  download: string;
  removed: boolean;
  clicked: boolean;
  remove(): void;
  click(): void;
}

afterEach(() => {
  globalThis.document = originalDocument;
  URL.createObjectURL = originalCreate;
  URL.revokeObjectURL = originalRevoke;
});

function installAnchor(): { anchors: FakeAnchor[]; appends: number } {
  const anchors: FakeAnchor[] = [];
  let appends = 0;
  globalThis.document = {
    createElement: () => {
      const anchor: FakeAnchor = {
        href: "",
        download: "",
        removed: false,
        clicked: false,
        remove() {
          this.removed = true;
        },
        click() {
          this.clicked = true;
        },
      };
      anchors.push(anchor);
      return anchor;
    },
    body: {
      appendChild(anchor: FakeAnchor) {
        appends += 1;
        return anchor;
      },
    },
  } as unknown as Document;
  return {
    anchors,
    get appends() {
      return appends;
    },
  };
}

describe("the shared download helper", () => {
  it("keeps the anchor attached until the browser starts the transfer", async () => {
    const fixture = installAnchor();
    saveUrl("blob:test", "report.md");
    const anchor = fixture.anchors[0];
    expect(fixture.appends).toBe(1);
    expect(anchor.clicked).toBe(true);
    expect(anchor.removed).toBe(false);
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(anchor.removed).toBe(true);
  });

  it("revokes an object URL only after the click task", async () => {
    const fixture = installAnchor();
    const revoked: string[] = [];
    URL.createObjectURL = () => "blob:created";
    URL.revokeObjectURL = (url: string) => {
      revoked.push(url);
    };
    saveDownload(new Blob(["payload"]), "chart.svg");
    expect(fixture.anchors[0]?.download).toBe("chart.svg");
    expect(fixture.anchors[0]?.clicked).toBe(true);
    expect(revoked).toEqual([]);
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(revoked).toEqual(["blob:created"]);
  });
});
