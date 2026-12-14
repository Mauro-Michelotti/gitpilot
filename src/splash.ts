// Splash screen: static markup and styles in index.html, outside #root so React never replaces
// it. It shows before the bundle has loaded and goes when boot() (actions.ts) has finished.

const splash = () => document.getElementById("splash");

/** Line under the progress bar, e.g. "Apertura dei repository… 2/5". */
export function splashStatus(text: string) {
  const el = splash()?.querySelector(".splash-status");
  if (el) el.textContent = text;
}

/** Fade the splash out, then take it away (also without the transition, e.g. reduced motion). */
export function hideSplash() {
  const el = splash();
  if (!el) return;
  const remove = () => el.remove();
  el.addEventListener("transitionend", remove, { once: true });
  setTimeout(remove, 400);
  el.classList.add("splash-out");
}
