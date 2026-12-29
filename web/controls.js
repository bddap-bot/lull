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
    const card = document.createElement("button");
    const image = new Image();
    image.alt = "";
    image.loading = "lazy";
    image.src = name.toLowerCase() + ".jpg";
    card.append(image, name);
    card.onclick = () => choose(Number(button.dataset.index));
    cards.append(card);
  };

  let fade;
  const hide = () => root.classList.remove("revealed");
  const reveal = () => {
    if (current === undefined) return;
    dismiss();
    if (!chooser.hidden) return;
    root.classList.add("revealed");
    clearTimeout(fade);
    fade = setTimeout(hide, 3000);
  };
  for (const type of ["pointerdown", "pointermove", "pointerup"]) addEventListener(type, reveal);

  const press = (code) => {
    for (const type of ["keydown", "keyup"]) piece.dispatchEvent(new KeyboardEvent(type, { code }));
  };

  const guide = document.getElementById("guide");
  const chooser = document.getElementById("chooser");
  const cards = document.getElementById("cards");
  let current, cursor;
  const mark = (index) => {
    cursor = (index + count) % count;
    for (const card of cards.children) card.ariaCurrent = String(card === cards.children[cursor]);
    cards.children[cursor].scrollIntoView({ block: "nearest" });
  };
  const closeChooser = () => {
    chooser.hidden = true;
    piece.focus();
  };
  const choose = (index) => {
    pendingPick = index;
    closeChooser();
  };
  const dismiss = () => guide.classList.add("faded");
  function navigate(code) {
    if (current === undefined) return;
    dismiss();
    hide();
    if (code === "Escape") {
      if (!chooser.hidden) closeChooser();
      else if (window.leaveGallery) window.leaveGallery();
      else if (document.fullscreenElement) toggleFullscreen();
      return;
    }
    if (sound === "waiting") press("Space");
    if (code === "KeyS") {
      closeChooser();
      press("KeyS");
    } else if (code === "Enter") {
      if (!chooser.hidden) choose(cursor);
      else {
        chooser.hidden = false;
        mark(current);
      }
    } else {
      const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -3, ArrowDown: 3 }[code];
      if (!chooser.hidden) mark(cursor + step);
      else if (Math.abs(step) === 1) choose((current + step + count) % count);
    }
  }
  const bindings = new Map([
    [0, "Enter"], [1, "Escape"], [3, "KeyS"],
    [12, "ArrowUp"], [13, "ArrowDown"], [14, "ArrowLeft"], [15, "ArrowRight"],
  ]);
  const keys = [...bindings.values()];
  addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.code === "Enter" && event.target.closest?.("button")) return;
    if (event.code === "KeyS" || /^Digit/.test(event.code)) {
      dismiss();
      closeChooser();
    } else if (keys.includes(event.code)) {
      event.preventDefault();
      if (!event.repeat) navigate(event.code);
    }
  });
  let held = new Set();
  function readPad() {
    const down = new Set();
    for (const pad of navigator.getGamepads?.() ?? []) {
      if (pad?.mapping !== "standard") continue;
      for (const [button, key] of bindings) if (pad.buttons[button]?.pressed) down.add(key);
      const [x, y] = pad.axes;
      if (Math.abs(x) > .55) down.add(x < 0 ? "ArrowLeft" : "ArrowRight");
      if (Math.abs(y) > .55) down.add(y < 0 ? "ArrowUp" : "ArrowDown");
    }
    if (document.hasFocus()) {
      for (const code of down) if (!held.has(code)) navigate(code);
    }
    held = down;
    requestAnimationFrame(readPad);
  }
  requestAnimationFrame(readPad);

  let sound;
  window.galleryChanged = (selected, shuffle, heard) => {
    if (current === undefined) {
      guide.hidden = false;
      setTimeout(dismiss, 5000);
    }
    current = selected;
    sound = ["waiting", "on", "off"][heard];
    controls.dataset.sound = sound;
    const activeKey = shuffle ? "KeyS" : `Digit${selected + 1}`;
    for (const button of buttons) {
      button.setAttribute("aria-pressed", button.dataset.key === "KeyM" ? sound === "on" : button.dataset.key === activeKey);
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
