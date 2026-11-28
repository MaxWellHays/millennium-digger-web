// Installable app support: service worker + keep the screen awake while the
// page is visible (Screen Wake Lock API, where available).
if ("serviceWorker" in navigator && location.protocol !== "file:") {
  navigator.serviceWorker.register("sw.js").catch(() => {});
}
(function () {
  let lock = null;
  async function wake() {
    try {
      if (!lock && "wakeLock" in navigator && document.visibilityState === "visible") {
        lock = await navigator.wakeLock.request("screen");
        lock.addEventListener("release", () => { lock = null; });
      }
    } catch (e) { lock = null; }
  }
  ["touchstart", "mousedown", "keydown"].forEach((ev) => window.addEventListener(ev, wake, { passive: true }));
  document.addEventListener("visibilitychange", wake);
})();
