/** Monday-first week containing `now`. */
export function week(now: Date): { day: number; label: string; today: boolean }[] {
  const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - ((now.getDay() + 6) % 7));
  return ["S", "S", "R", "K", "J", "S", "M"].map((label, i) => {
    const d = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
    return { day: d.getDate(), label, today: d.toDateString() === now.toDateString() };
  });
}

/** Whole days from today until an ISO date (yyyy-mm-dd); null when unset or past. */
export function daysUntil(date: string, now: Date): number | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  if (!m) return null;
  const days = Math.round((Date.UTC(+m[1], +m[2] - 1, +m[3]) - Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())) / 86_400_000);
  return days < 0 ? null : days;
}
