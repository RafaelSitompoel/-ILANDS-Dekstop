/** Timestamp based, so a sleeping or throttled window never drifts. */
export interface Timer { endsAt: number | null; remaining: number }
export interface Stopwatch { startedAt: number | null; elapsed: number }

export const idle = (): Timer => ({ endsAt: null, remaining: 0 });
export const zero = (): Stopwatch => ({ startedAt: null, elapsed: 0 });

export const startTimer = (ms: number, now: number): Timer => ({ endsAt: now + ms, remaining: ms });
export const pauseTimer = (t: Timer, now: number): Timer =>
  t.endsAt ? { endsAt: null, remaining: Math.max(0, t.endsAt - now) } : t;
export const resumeTimer = (t: Timer, now: number): Timer =>
  !t.endsAt && t.remaining > 0 ? startTimer(t.remaining, now) : t;
export const timerLeft = (t: Timer, now: number) => (t.endsAt ? Math.max(0, t.endsAt - now) : t.remaining);

export const toggleStopwatch = (s: Stopwatch, now: number): Stopwatch =>
  s.startedAt ? { startedAt: null, elapsed: s.elapsed + now - s.startedAt } : { ...s, startedAt: now };
export const stopwatchValue = (s: Stopwatch, now: number) => s.elapsed + (s.startedAt ? now - s.startedAt : 0);
