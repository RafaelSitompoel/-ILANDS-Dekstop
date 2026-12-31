import { describe, expect, it } from "vitest";
import { downloads, type Release } from "./releases";

const asset = (name: string) => ({ name, browser_download_url: `https://x/${name}`, size: 1 });

describe("download center", () => {
  it("shows nothing without a release", () => expect(downloads(undefined)).toEqual([]));
  it("lists only published files", () => {
    const release = { assets: ["ILANDS_1.0.0_x64-setup.exe", "ILANDS_1.0.0_x64-setup.exe.sig", "ILANDS_1.0.0_amd64.deb"].map(asset) } as Release;
    expect(downloads(release).map((d) => d.label)).toEqual(["Windows x64 (.exe)", "Linux Ubuntu / Debian (.deb)"]);
  });
});
