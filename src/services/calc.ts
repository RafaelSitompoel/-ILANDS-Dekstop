/** Quick math and currency questions, answered without sending anything to an AI. */
export interface CurrencyQuery { amount: number; from: string; to: string }

const number = (text: string) => Number(text.replace(",", "."));

export function parseCurrency(input: string): CurrencyQuery | null {
  const m = /^\s*(\d+(?:[.,]\d+)?)\s*([a-z]{3})\s+(?:(?:to|ke|in)\s+)?([a-z]{3})\s*=?\s*$/i.exec(input);
  return m ? { amount: number(m[1]), from: m[2].toUpperCase(), to: m[3].toUpperCase() } : null;
}

/** Evaluates + - * / ^ %, brackets and "15% dari 200". Returns null when it is not arithmetic. */
export function calculate(input: string): number | null {
  const text = input.toLowerCase().replace(/=\s*$/, "").replace(/×|x/g, "*").replace(/÷|:/g, "/").replace(/%\s*(of|dari)/g, "%*");
  if (!/[-+*/^%]/.test(text) || !/^[\d\s.,+\-*/^%()]+$/.test(text)) return null;
  const tokens = text.match(/\d+(?:[.,]\d+)?|[-+*/^%()]/g) ?? [];
  let i = 0;
  const take = (t: string) => (tokens[i] === t ? (i++, true) : false);
  const sum = (): number => {
    let v = product();
    for (;;) {
      if (take("+")) v += product();
      else if (take("-")) v -= product();
      else return v;
    }
  };
  const product = (): number => {
    let v = unary();
    for (;;) {
      if (take("*")) v *= unary();
      else if (take("/")) v /= unary();
      else return v;
    }
  };
  const unary = (): number => (take("-") ? -unary() : power());
  const power = (): number => {
    const base = primary();
    return take("^") ? base ** unary() : base;
  };
  const primary = (): number => {
    let v: number;
    if (take("(")) {
      v = sum();
      if (!take(")")) return NaN;
    } else v = /^\d/.test(tokens[i] ?? "") ? number(tokens[i++]) : NaN;
    while (take("%")) v /= 100;
    return v;
  };
  const value = sum();
  return i === tokens.length && Number.isFinite(value) ? value : null;
}

export const formatNumber = (n: number) => n.toLocaleString("id-ID", { maximumFractionDigits: Math.abs(n) >= 100 ? 2 : 6 });
