export interface Task {
  id: number;
  title: string;
  /** Local calendar day, yyyy-mm-dd. */
  date: string;
  /** HH:MM, or empty for an all-day task. */
  time: string;
  done: boolean;
  notified: boolean;
}

const two = (n: number) => String(n).padStart(2, "0");
export const isoDate = (d: Date) => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;

/** When the reminder should fire; null for all-day tasks. */
export function dueAt(t: Task): number | null {
  return t.time ? new Date(`${t.date}T${t.time}`).getTime() : null;
}

export const dueNow = (tasks: Task[], now: number) =>
  tasks.filter((t) => !t.done && !t.notified && t.time && dueAt(t)! <= now);

export const forDay = (tasks: Task[], date: string) =>
  tasks.filter((t) => t.date === date).sort((a, b) => (a.time || "99").localeCompare(b.time || "99") || a.id - b.id);

/** Six Monday-first weeks covering a month (month is 0-based). */
export function monthGrid(year: number, month: number): { date: string; day: number; inMonth: boolean }[] {
  const lead = (new Date(year, month, 1).getDay() + 6) % 7;
  return Array.from({ length: 42 }, (_, i) => {
    const d = new Date(year, month, 1 - lead + i);
    return { date: isoDate(d), day: d.getDate(), inMonth: d.getMonth() === month };
  });
}
