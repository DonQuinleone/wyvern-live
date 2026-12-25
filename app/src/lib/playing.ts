export interface Segment {
  from: number;
  to: number;
  times: number | null;
}

export type Curve = "s" | "linear" | "slow_start" | "fast_start" | "equal_power";

export function progress(curve: Curve, t: number): number {
  switch (curve) {
    case "s":
      return t * t * (3 - 2 * t);
    case "slow_start":
      return t * t;
    case "fast_start":
      return 1 - (1 - t) ** 2;
    default:
      return t;
  }
}

/** Frames the plan lasts, which may be for ever. */
export function lengthOf(plan: Segment[]): number {
  return plan.reduce((n, s) => n + (s.to - s.from) * (s.times ?? Infinity), 0);
}

/**
 * The frame of the file showing after `played` frames, and the next place where the film jumps
 * rather than running on. Nothing once the plan is over.
 */
export function where(plan: Segment[], played: number): { frame: number; jump: { after: number; to: number } | null } | null {
  let start = 0;
  for (const [i, s] of plan.entries()) {
    const pass = s.to - s.from;
    const times = s.times ?? Infinity;
    if (played >= start + pass * times) {
      start += pass * times;
      continue;
    }
    const into = Math.floor((played - start) / pass);
    const frame = s.from + ((played - start) % pass);
    if (into + 1 < times) return { frame, jump: { after: start + (into + 1) * pass, to: s.from } };
    let after = start + pass * times;
    for (let j = i + 1; j < plan.length; j++) {
      const last = plan[j - 1]!;
      const next = plan[j]!;
      if (next.from !== last.to) return { frame, jump: { after, to: next.from } };
      if (next.times !== 1) return { frame, jump: { after: after + next.to - next.from, to: next.from } };
      after += next.to - next.from;
    }
    return { frame, jump: null };
  }
  return null;
}

/** The plan with everything after `after` frames replaced. */
export function splice(plan: Segment[], after: number, rest: Segment[]): Segment[] {
  const kept: Segment[] = [];
  let left = after;
  for (const s of plan) {
    const pass = s.to - s.from;
    const whole = Math.min(s.times ?? Infinity, Math.floor(left / pass));
    if (whole > 0) kept.push({ ...s, times: whole });
    left -= whole * pass;
    if (whole < (s.times ?? Infinity)) {
      if (left > 0) kept.push({ from: s.from, to: s.from + left, times: 1 });
      break;
    }
  }
  return [...kept, ...rest];
}
