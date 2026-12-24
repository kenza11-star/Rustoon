// The DOM front end. Rules and saved data live in the Rust session.
import init, { Session } from "./pkg/rustoon_web.js";

const STORAGE_KEY = "rustoon.v1";
const KEEP_AROUND = 4;
const view = document.querySelector("#view");
const message = document.querySelector("#message");
let session;
let reader = null;

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name.startsWith("on")) node.addEventListener(name.slice(2), value);
    else if (name in node) node[name] = value;
    else node.setAttribute(name, value);
  }
  node.append(...children.filter((c) => c !== null && c !== undefined));
  return node;
}

function report(error) {
  message.textContent = error?.message ?? String(error);
  message.hidden = false;
}

function save() {
  try {
    localStorage.setItem(STORAGE_KEY, session.snapshot());
  } catch {
    report("This browser is not saving data; changes last until the tab closes.");
  }
}

function restore() {
  let saved = null;
  try {
    saved = localStorage.getItem(STORAGE_KEY);
  } catch {
    // Storage is blocked: start empty.
  }
  try {
    return new Session(saved ?? undefined);
  } catch (error) {
    // Keep the unreadable copy instead of overwriting it.
    localStorage.setItem(`${STORAGE_KEY}.unreadable`, saved);
    report(`${error.message}. Started empty; the old data was set aside.`);
    return new Session();
  }
}

const data = (text) => JSON.parse(text);
const titleLink = (content, detail) =>
  el("li", {}, el("a", { className: "card", href: `#/title/${content.key.content_id}` },
    content.title, el("span", { className: "muted", textContent: detail })));

function titles(items, empty, detail = (c) => c.authors.join(", ")) {
  if (!items.length) return el("p", { className: "muted", textContent: empty });
  return el("ul", { className: "list" }, ...items.map((c) => titleLink(c, detail(c))));
}

function browse() {
  const results = el("div", { "aria-live": "polite" });
  const show = (query) => results.replaceChildren(titles(data(session.search(query)), "No titles found"));
  const search = el("input", {
    type: "search", placeholder: "Search titles", "aria-label": "Search titles",
    oninput: (event) => show(event.target.value),
  });
  show("");
  view.replaceChildren(el("h1", { textContent: "Browse" }), search, results,
    el("p", { className: "muted", textContent: "The web build offers the offline sample source only." }));
}

function library() {
  view.replaceChildren(el("h1", { textContent: "Library" }),
    titles(data(session.library()), "Your library is empty"));
}

function history() {
  const entries = data(session.history());
  const rows = entries.map((h) => el("li", {},
    el("a", { className: "card", href: `#/read/${h.content.key.content_id}/${h.progress.chapter_id}` },
      h.content.title,
      el("span", { className: "muted",
        textContent: `${h.chapter_title}, page ${h.progress.page_index + 1} of ${h.progress.page_count}` })),
    el("button", { textContent: "Remove from history", onclick: () => {
      session.clear_history(h.content.key.content_id);
      save();
      history();
    } })));
  view.replaceChildren(el("h1", { textContent: "History" }),
    rows.length ? el("ul", { className: "list" }, ...rows)
      : el("p", { className: "muted", textContent: "No reading history" }));
}

function details(id) {
  const d = data(session.details(id));
  save();
  view.replaceChildren(
    el("h1", { textContent: d.content.title }),
    el("p", { textContent: d.content.description ?? "" }),
    el("p", { className: "muted", textContent: d.content.license.attribution ?? d.content.license.name }),
    el("button", { textContent: d.in_library ? "Remove from library" : "Add to library", onclick: () => {
      session.set_in_library(id, !d.in_library);
      save();
      details(id);
    } }),
    el("h2", { textContent: "Chapters" }),
    el("ul", { className: "list" }, ...d.chapters.map((c) =>
      el("li", {}, el("a", { className: "card", href: `#/read/${id}/${c.id}`, textContent: c.title })))),
  );
}

function settings() {
  const current = data(session.settings());
  const choice = (label, field, options) => el("label", {}, label,
    el("select", { onchange: (event) => {
      current[field] = event.target.value;
      session.save_settings(JSON.stringify(current));
      save();
    } }, ...options.map(([value, text]) =>
      el("option", { value, textContent: text, selected: current[field] === value }))));
  view.replaceChildren(el("h1", { textContent: "Settings" }), el("div", { className: "settings" },
    choice("Reading mode", "mode", [["Vertical", "Vertical"], ["Horizontal", "Paged"]]),
    choice("Direction", "direction", [["LeftToRight", "Left to right"], ["RightToLeft", "Right to left"]]),
    choice("Page fit", "fit", [["Width", "Fit width"], ["Height", "Fit height"], ["Screen", "Fit screen"]]),
    choice("Background", "background", [["Black", "Black"], ["Gray", "Gray"], ["White", "White"]])),
    ...backupControls());
}

function backupControls() {
  const outcome = el("p", { role: "status" });
  const download = () => {
    const url = URL.createObjectURL(new Blob([session.export_backup()], { type: "application/json" }));
    el("a", { href: url, download: "rustoon-backup.json" }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  };
  const restoreFile = async (event) => {
    const [file] = event.target.files;
    if (!file) return;
    try {
      if (file.size > 16 * 1024 * 1024) throw new Error("That file is too large to be a backup");
      const summary = data(session.restore_backup(await file.text()));
      save();
      settings();
      view.querySelector("[role=status]").textContent = `Restored ${summary.titles} titles`;
    } catch (error) {
      outcome.textContent = error.message;
    }
    event.target.value = "";
  };
  return [
    el("h2", { textContent: "Backup" }),
    el("p", { className: "muted",
      textContent: "Restoring adds to what is here. The file is not encrypted and shows what you have read." }),
    el("p", {}, el("button", { textContent: "Save backup", onclick: download })),
    el("p", {}, el("label", {}, "Restore backup ",
      el("input", { type: "file", accept: "application/json,.json", onchange: restoreFile }))),
    outcome,
  ];
}

// ---- Reader ----------------------------------------------------------------

function openReader(id, chapter) {
  const info = data(session.open_chapter(id, chapter));
  const config = data(session.settings());
  reader = { id, chapter, info, config, page: info.page, offset: info.offset, urls: new Map(), ready: false };
  document.body.classList.add("reading");

  const status = el("span", { id: "status", role: "status" });
  const bookmark = el("button", { onclick: () => {
    const on = session.toggle_bookmark(id, chapter, reader.page);
    const set = new Set(info.bookmarked_pages);
    on ? set.add(reader.page) : set.delete(reader.page);
    info.bookmarked_pages = [...set];
    save();
    showStatus();
  } });
  const pages = el("div", {
    className: `pages ${config.background.toLowerCase()} ${config.fit.toLowerCase()}`,
  });
  // On narrow screens only the first word is shown; the name stays complete.
  const chapterButton = (word, target) => el("button", {
    "aria-label": `${word} chapter`, disabled: !target,
    onclick: () => { location.hash = `#/read/${id}/${target}`; },
  }, word, el("span", { className: "wide", textContent: " chapter" }));
  Object.assign(reader, { status, bookmark, pages });

  view.replaceChildren(
    el("div", { className: "toolbar" },
      el("button", { textContent: "Back", onclick: leaveReader }),
      el("h1", { textContent: info.title }),
      status,
      chapterButton("Previous", info.previous_chapter),
      chapterButton("Next", info.next_chapter),
      config.mode === "Horizontal" ? el("button", { textContent: "◀", "aria-label": "Page left", onclick: () => turn(false) }) : null,
      config.mode === "Horizontal" ? el("button", { textContent: "▶", "aria-label": "Page right", onclick: () => turn(true) }) : null,
      bookmark),
    pages,
  );

  if (config.mode === "Vertical") {
    for (let i = 0; i < info.page_count; i++) pages.append(slot(i));
    loadAround(reader.page);
    showStatus();
    resume(reader);
  } else {
    pages.addEventListener("click", (event) => {
      const x = event.clientX / window.innerWidth;
      if (x < 1 / 3) turn(false);
      else if (x > 2 / 3) turn(true);
    });
    goTo(reader.page);
    reader.ready = true;
  }
}

function slot(index) {
  const image = el("img", { alt: `Page ${index + 1} of ${reader.info.page_count}` });
  image.style.setProperty("--ratio", "2 / 3");
  image.addEventListener("load", () => {
    image.style.setProperty("--ratio", `${image.naturalWidth} / ${image.naturalHeight}`);
  });
  return el("figure", { className: "page", "data-page": index }, image);
}

/** Gives nearby pages an image and takes it away from distant ones. */
function loadAround(page) {
  const wanted = new Set([page, ...session.prefetch(page, reader.info.page_count)]);
  for (const figure of reader.pages.children) {
    const index = Number(figure.dataset.page);
    const image = figure.firstChild;
    if (wanted.has(index) && !reader.urls.has(index)) {
      try {
        const png = session.page_png(reader.id, reader.chapter, index);
        const url = URL.createObjectURL(new Blob([png], { type: "image/png" }));
        reader.urls.set(index, url);
        image.src = url;
      } catch (error) {
        report(error);
      }
    } else if (!wanted.has(index) && Math.abs(index - page) > KEEP_AROUND && reader.urls.has(index)) {
      URL.revokeObjectURL(reader.urls.get(index));
      reader.urls.delete(index);
      image.removeAttribute("src");
    }
  }
}

const toolbarHeight = () => view.querySelector(".toolbar")?.offsetHeight ?? 0;

async function resume(opened) {
  const figure = opened.pages.children[opened.page];
  await figure.firstChild.decode().catch(() => {});
  if (reader !== opened) return;
  if (opened.page > 0 || opened.offset > 0) {
    const top = figure.getBoundingClientRect().top + window.scrollY - toolbarHeight();
    window.scrollTo(0, Math.ceil(top + opened.offset * figure.offsetHeight));
  }
  requestAnimationFrame(() => {
    if (reader === opened) opened.ready = true;
  });
}

function onScroll() {
  if (!reader?.ready || reader.config.mode !== "Vertical") return;
  const line = toolbarHeight() + 1;
  const figures = [...reader.pages.children];
  let index = figures.findIndex((f) => f.getBoundingClientRect().bottom > line);
  if (index < 0) index = figures.length - 1;
  const box = figures[index].getBoundingClientRect();
  let offset = Math.min(1, Math.max(0, (line - 1 - box.top) / box.height));
  if (window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 2) {
    index = figures.length - 1;
    offset = 0;
  }
  const moved = index !== reader.page;
  reader.page = index;
  reader.offset = offset;
  if (moved) {
    loadAround(index);
    showStatus();
    remember();
  }
}

function showStatus() {
  reader.status.textContent = `Page ${reader.page + 1} of ${reader.info.page_count}`;
  const marked = reader.info.bookmarked_pages.includes(reader.page);
  reader.bookmark.textContent = marked ? "★ Bookmarked" : "☆ Bookmark";
  reader.bookmark.setAttribute("aria-label", marked ? "Remove bookmark" : "Bookmark page");
}

function remember() {
  if (!reader?.ready && reader?.config.mode === "Vertical") return;
  session.save_progress(reader.id, reader.chapter, reader.page, reader.info.page_count, reader.offset);
  save();
}

/** Shows one page in paged mode. */
function goTo(page) {
  reader.page = Math.max(0, Math.min(page, reader.info.page_count - 1));
  reader.offset = 0;
  const figure = slot(reader.page);
  reader.pages.replaceChildren(figure);
  for (const url of reader.urls.values()) URL.revokeObjectURL(url);
  reader.urls.clear();
  loadAround(reader.page);
  showStatus();
  session.save_progress(reader.id, reader.chapter, reader.page, reader.info.page_count, 0);
  save();
  window.scrollTo(0, 0);
}

function turn(right) {
  const next = data(session.step(reader.page, reader.info.page_count, right));
  if (next.kind === "page") {
    if (reader.config.mode === "Horizontal") goTo(next.index);
    else reader.pages.children[next.index].scrollIntoView();
    return;
  }
  const target = next.kind === "next_chapter" ? reader.info.next_chapter : reader.info.previous_chapter;
  if (target) location.hash = `#/read/${reader.id}/${target}`;
}

function closeReader() {
  if (!reader) return;
  remember();
  for (const url of reader.urls.values()) URL.revokeObjectURL(url);
  reader = null;
  document.body.classList.remove("reading");
}

function leaveReader() {
  location.hash = `#/title/${reader.id}`;
}

function onKey(event) {
  if (!reader || event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key === "Escape") leaveReader();
  else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
    event.preventDefault();
    turn(event.key === "ArrowRight");
  } else if (reader.config.mode === "Horizontal" && (event.key === "Home" || event.key === "End")) {
    event.preventDefault();
    goTo(event.key === "Home" ? 0 : reader.info.page_count - 1);
  }
}

// ---- Routing ---------------------------------------------------------------

function route() {
  closeReader();
  message.hidden = true;
  message.textContent = "";
  const [name, id, chapter] = location.hash.replace(/^#\//, "").split("/").map(decodeURIComponent);
  for (const link of document.querySelectorAll("nav a")) {
    if (link.hash === `#/${name || "browse"}`) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  }
  window.scrollTo(0, 0);
  try {
    if (name === "library") library();
    else if (name === "history") history();
    else if (name === "settings") settings();
    else if (name === "title") details(id);
    else if (name === "read") openReader(id, chapter);
    else browse();
  } catch (error) {
    view.replaceChildren(el("p", {}, el("a", { href: "#/browse", textContent: "Back to browse" })));
    report(error);
  }
}

await init();
session = restore();
window.addEventListener("hashchange", route);
window.addEventListener("scroll", () => requestAnimationFrame(onScroll), { passive: true });
window.addEventListener("keydown", onKey);
window.addEventListener("pagehide", () => reader && remember());
route();
view.dataset.ready = "true";
