const CYCLE = 29.530588853;
const NEW_MOON = Date.UTC(2000, 0, 6, 18, 14);

export function moonPhase(now: number): { age: number; lit: number; name: string } {
  const age = ((((now - NEW_MOON) / 86_400_000) % CYCLE) + CYCLE) % CYCLE;
  const names = ["Bulan baru", "Sabit awal", "Paruh awal", "Cembung awal", "Purnama", "Cembung akhir", "Paruh akhir", "Sabit akhir"];
  return { age, lit: (1 - Math.cos((2 * Math.PI * age) / CYCLE)) / 2, name: names[Math.round((age / CYCLE) * 8) % 8] };
}
