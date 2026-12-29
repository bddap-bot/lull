"use strict";
const direct = new URLSearchParams(location.search).get("piece");
let pendingPick = -1;
function takePick() {
  const pick = pendingPick;
  pendingPick = -1;
  return pick;
}

function registerPlace(namePtr, nameLen, titlePtr, titleLen, listed) {
  const decoder = new TextDecoder();
  const name = decoder.decode(getArray(namePtr, Uint8Array, nameLen));
  const title = decoder.decode(getArray(titlePtr, Uint8Array, titleLen));
  if (listed) window.addPlace?.(name, title);
  return Number(name.toLowerCase() === direct);
}

if (!("screensaver" in document.documentElement.dataset)) {
  const root = document.documentElement;
  const piece = document.getElementById("glcanvas");
  document.body.append(document.getElementById("controls-template").content);
  const controls = document.getElementById("controls");
  const fullscreen = document.getElementById("fullscreen");
  const buttons = [...controls.querySelectorAll("button[data-key]")];

  const shuffleButton = controls.querySelector("[data-key=KeyS]");
  let count = 0;
  window.addPlace = (name, title) => {
    const button = document.createElement("button");
    button.textContent = name;
    button.title = title;
    button.dataset.index = count;
    button.dataset.key = `Digit${++count}`;
    if (count <= 9) piece.setAttribute("aria-label", piece.getAttribute("aria-label") + ` ${count} ${name}.`);
    shuffleButton.before(button);
    buttons.push(button);
  };

  let fade;
  const hide = () => root.classList.remove("revealed");
  const reveal = () => {
    root.classList.add("revealed");
    clearTimeout(fade);
    fade = setTimeout(hide, 3000);
  };
  for (const type of ["pointerdown", "pointermove", "pointerup"]) addEventListener(type, reveal);

  const press = (code) => {
    for (const type of ["keydown", "keyup"]) piece.dispatchEvent(new KeyboardEvent(type, { code }));
  };

  let sound;
  window.galleryChanged = (selected, shuffle, heard) => {
    sound = ["waiting", "on", "off"][heard];
    controls.dataset.sound = sound;
    const current = shuffle ? "KeyS" : `Digit${selected + 1}`;
    for (const button of buttons) {
      button.setAttribute("aria-pressed", button.dataset.key === "KeyM" ? sound === "on" : button.dataset.key === current);
    }
  };

  const toggleFullscreen = () => {
    const turn = document.fullscreenElement
      ? document.exitFullscreen()
      : root.requestFullscreen({ navigationUI: "hide" });
    turn.catch((refusal) => console.warn(refusal));
  };
  controls.addEventListener("click", ({ target }) => {
    const button = target.closest("button");
    if (!button) return;
    if (sound === "waiting" && button.dataset.key !== "KeyM") press("Space");
    if (button === fullscreen) toggleFullscreen();
    else if (button.dataset.index !== undefined) pendingPick = Number(button.dataset.index);
    else press(button.dataset.key);
  });
  // The piece keeps the keyboard when a pointer presses a button.
  controls.addEventListener("mousedown", (event) => event.preventDefault());
  addEventListener("keydown", (event) => {
    if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.code === "KeyF" && document.fullscreenEnabled) toggleFullscreen();
    if (event.code === "KeyH") root.classList.contains("revealed") ? hide() : reveal();
  });

  fullscreen.hidden = !document.fullscreenEnabled;
  // Safari on an iPhone has no fullscreen for a page, but opens one from the Home Screen without its bars.
  document.getElementById("home-screen-hint").hidden = document.fullscreenEnabled || navigator.standalone !== false;

  let lock = null;
  const keepAwake = async () => {
    const before = lock;
    const wanted = (document.fullscreenElement || navigator.standalone) && document.visibilityState === "visible";
    lock = wanted && navigator.wakeLock ? navigator.wakeLock.request("screen").catch(() => null) : null;
    (await before)?.release();
  };
  document.addEventListener("fullscreenchange", () => {
    fullscreen.setAttribute("aria-label", document.fullscreenElement ? "Leave full screen" : "Full screen");
    root.classList.toggle("full", document.fullscreenElement !== null);
    keepAwake();
  });
  document.addEventListener("visibilitychange", keepAwake);
  addEventListener("pointerup", keepAwake);

  // A touch counts as a gesture only once it lifts, after the piece has asked for its sound.
  for (const type of ["pointerup", "touchend", "keydown"]) {
    addEventListener(type, () => { if (soundContext && soundContext.state !== "running") soundContext.resume(); });
  }
  controls.addEventListener("contextmenu", (event) => event.preventDefault());
  // Safari pinches regardless of touch-action.
  document.addEventListener("gesturestart", (event) => event.preventDefault());
}
