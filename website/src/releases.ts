/** Download buttons are built only from assets that really exist on GitHub Releases. */
export const REPO = "RafaelSitompoel/-ILANDS-Dekstop";

export interface Asset { name: string; browser_download_url: string; size: number }
export interface Release {
  tag_name: string; name: string | null; body: string | null; published_at: string;
  draft: boolean; prerelease: boolean; assets: Asset[];
}

export const platforms: [string, RegExp][] = [
  ["Windows x64 (.exe)", /_x64-setup\.exe$/],
  ["Windows x86 32-bit (.exe)", /_x86-setup\.exe$/],
  ["macOS Intel (.dmg)", /_x64\.dmg$/],
  ["macOS Apple Silicon (.dmg)", /_aarch64\.dmg$/],
  ["Linux Ubuntu / Debian (.deb)", /_amd64\.deb$/],
  ["Linux Fedora (.rpm)", /\.x86_64\.rpm$/],
  ["Linux AppImage", /_amd64\.AppImage$/],
  ["Linux Flatpak", /\.flatpak$/],
  ["Arch Linux (.pkg.tar.zst)", /\.pkg\.tar\.zst$/],
];

export function downloads(release: Release | undefined) {
  if (!release) return [];
  return platforms.flatMap(([label, pattern]) => {
    const asset = release.assets.find((a) => pattern.test(a.name));
    return asset ? [{ label, asset }] : [];
  });
}

export async function fetchReleases(): Promise<Release[]> {
  const res = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=20`);
  if (!res.ok) throw new Error(`GitHub API ${res.status}`);
  return ((await res.json()) as Release[]).filter((r) => !r.draft && !r.prerelease);
}
