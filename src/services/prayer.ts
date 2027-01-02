/** Prayer times worked out on this computer from the sun's position. */
export type Method = "kemenag" | "mwl" | "isna" | "egypt" | "makkah";
export interface Prayer { name: string; at: number }

const METHODS: Record<Method, { fajr: number; isha: number | null; margin: number }> = {
  // Indonesian tables add a couple of minutes of precaution (ihtiyati).
  kemenag: { fajr: 20, isha: 18, margin: 2 },
  mwl: { fajr: 18, isha: 17, margin: 0 },
  isna: { fajr: 15, isha: 15, margin: 0 },
  egypt: { fajr: 19.5, isha: 17.5, margin: 0 },
  makkah: { fajr: 18.5, isha: null, margin: 0 },
};

const rad = (d: number) => (d * Math.PI) / 180;
const deg = (r: number) => (r * 180) / Math.PI;
const wrap = (v: number, max: number) => ((v % max) + max) % max;

/** The five prayers for the calendar day of `day` at a place. */
export function prayerTimes(day: Date, latitude: number, longitude: number, method: Method): Prayer[] {
  const midnight = Date.UTC(day.getFullYear(), day.getMonth(), day.getDate());
  const d = midnight / 86_400_000 + 2440587.5 + 0.5 - longitude / 360 - 2451545;
  const g = rad(wrap(357.529 + 0.98560028 * d, 360));
  const q = wrap(280.459 + 0.98564736 * d, 360);
  const L = rad(q + 1.915 * Math.sin(g) + 0.02 * Math.sin(2 * g));
  const e = rad(23.439 - 0.00000036 * d);
  const ra = wrap(deg(Math.atan2(Math.cos(e) * Math.sin(L), Math.cos(L))) / 15, 24);
  const decl = Math.asin(Math.sin(e) * Math.sin(L));
  const equation = wrap(q / 15 - ra + 12, 24) - 12;
  const noon = 12 - longitude / 15 - equation;
  const lat = rad(latitude);
  /** Hours from noon until the sun reaches an altitude; clamped near the poles. */
  const angle = (altitude: number) => {
    const c = (Math.sin(altitude) - Math.sin(lat) * Math.sin(decl)) / (Math.cos(lat) * Math.cos(decl));
    return deg(Math.acos(Math.max(-1, Math.min(1, c)))) / 15;
  };
  const m = METHODS[method];
  const sunset = noon + angle(rad(-0.833));
  const asr = noon + angle(Math.atan(1 / (1 + Math.tan(Math.abs(lat - decl)))));
  const hours: [string, number][] = [
    ["Subuh", noon - angle(rad(-m.fajr))],
    ["Dzuhur", noon],
    ["Ashar", asr],
    ["Maghrib", sunset],
    ["Isya", m.isha === null ? sunset + 1.5 : noon + angle(rad(-m.isha))],
  ];
  return hours.map(([name, h]) => ({ name, at: Math.ceil((midnight + (h * 3600 + m.margin * 60) * 1000) / 60_000) * 60_000 }));
}

export function nextPrayer(now: number, latitude: number, longitude: number, method: Method): Prayer {
  const today = prayerTimes(new Date(now), latitude, longitude, method).find((p) => p.at > now);
  return today ?? prayerTimes(new Date(now + 86_400_000), latitude, longitude, method)[0];
}
