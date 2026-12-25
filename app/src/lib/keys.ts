import type { Cue, Show, Trigger } from "./types.ts";

const TAKEN = [" ", "Escape", "Enter", "Tab", "Delete", "Backspace", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End", "p", "v"];

/** The key as a show stores it, or nothing when it has another job. */
export function keyOf(event: KeyboardEvent): string | null {
  if (event.metaKey || event.ctrlKey || event.altKey || ["Shift", "CapsLock", "Dead"].includes(event.key)) return null;
  const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
  return TAKEN.includes(key) ? null : key;
}

export const keyName = (key: string) => (key.length === 1 ? key.toUpperCase() : key);

export function cuesOn(show: Show, key: string): Cue[] {
  const hears = (trigger: Trigger) => trigger.by === "key" && trigger.key === key;
  const visit = (cues: Cue[]): Cue[] =>
    cues.flatMap((c) => [...(c.triggers?.some(hears) ? [c] : []), ...(c.type === "group" ? visit(c.cues) : [])]);
  return show.lists.flatMap((l) => visit(l.cues));
}
