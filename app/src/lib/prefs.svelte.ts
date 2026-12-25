/** Choices that belong to this computer rather than to a show. */
const usual = {
  theme: "system" as "system" | "dark" | "light",
  /** Percent of the usual text size. */
  size: 100,
  /** One setting for what starts a cue, or a pre-wait, post-wait and continue mode. */
  waits: "one" as "one" | "three",
  routing: "simple" as "simple" | "patch",
};

export const SIZES = [80, 90, 100, 110, 125, 150, 175, 200, 250, 300];

function kept(): typeof usual {
  try {
    return { ...usual, ...(JSON.parse(localStorage.getItem("prefs") ?? "{}") as object) };
  } catch {
    return { ...usual };
  }
}

export const prefs = $state(kept());

const dark = matchMedia("(prefers-color-scheme: dark)");

export function followPrefs(): void {
  const dress = () => {
    const theme = prefs.theme === "system" ? (dark.matches ? "dark" : "light") : prefs.theme;
    document.documentElement.dataset["theme"] = theme;
  };
  dark.addEventListener("change", dress);
  $effect(() => {
    dress();
    document.documentElement.style.fontSize = `${(14 * prefs.size) / 100}px`;
    localStorage.setItem("prefs", JSON.stringify(prefs));
  });
}

export function resize(by: -1 | 0 | 1): void {
  const at = SIZES.indexOf(prefs.size);
  prefs.size = by === 0 ? 100 : (SIZES[at + by] ?? prefs.size);
}
