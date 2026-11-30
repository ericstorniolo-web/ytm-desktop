// Runs inside the YouTube Music page. It only reads what is playing and
// clicks the page's own player buttons. It does not touch ads.
(function () {
  if (location.hostname !== "music.youtube.com" || window.__ytmDesktop) return;

  const q = (sel) => document.querySelector(sel);
  const video = () => q("video");

  function control(action) {
    if (action === "playpause") {
      const btn = q("#play-pause-button");
      if (btn) return btn.click();
      const v = video();
      if (v) v.paused ? v.play() : v.pause();
    } else if (action === "next") {
      q("ytmusic-player-bar .next-button")?.click();
    } else if (action === "previous") {
      q("ytmusic-player-bar .previous-button")?.click();
    }
  }

  function snapshot() {
    const md = navigator.mediaSession && navigator.mediaSession.metadata;
    const v = video();
    const art = md && md.artwork && md.artwork.length ? md.artwork[md.artwork.length - 1].src : "";
    return {
      title: md ? md.title : "",
      artist: md ? md.artist : "",
      album: md ? md.album : "",
      art,
      playing: !!(v && !v.paused && !v.ended),
      position: v ? Math.floor(v.currentTime || 0) : 0,
      duration: v && isFinite(v.duration) ? Math.floor(v.duration) : 0,
    };
  }

  let last = "";
  function report() {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (!invoke) return;
    const s = snapshot();
    const key = JSON.stringify(s);
    if (key === last) return;
    last = key;
    invoke("now_playing", { info: s }).catch(() => {});
  }

  window.__ytmDesktop = { control };
  setInterval(report, 1000);
})();
