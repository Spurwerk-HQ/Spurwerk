// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

"use strict";

const PAGE_LABELS = {
  "en-GB": {
    appearance: "Appearance",
    mode: "Colours on this page",
    modes: {
      system: "System",
      dark: "Dark",
      light: "Light",
      "dark-contrast": "Dark high contrast",
      "light-contrast": "Light high contrast",
    },
    paper: "Light paper",
    table: "Scrollable table",
  },
  de: {
    appearance: "Darstellung",
    mode: "Farben dieser Seite",
    modes: {
      system: "System",
      dark: "Dunkel",
      light: "Hell",
      "dark-contrast": "Dunkel mit hohem Kontrast",
      "light-contrast": "Hell mit hohem Kontrast",
    },
    paper: "Helles Papier",
    table: "Verschiebbare Tabelle",
  },
};

/** Applies the page choices through the Flieder web interface. */
function addAppearance(labels) {
  const root = document.documentElement;
  const details = document.createElement("details");
  details.className = "appearance";
  const summary = document.createElement("summary");
  summary.textContent = labels.appearance;

  const mode = document.createElement("select");
  for (const [value, name] of Object.entries(labels.modes)) {
    mode.add(new Option(name, value));
  }
  mode.addEventListener("change", () => {
    root.dataset.mode = mode.value;
  });
  const choice = document.createElement("label");
  choice.append(labels.mode, mode);

  const paper = document.createElement("input");
  paper.type = "checkbox";
  paper.addEventListener("change", () => {
    if (paper.checked) {
      root.dataset.print = "light";
    } else {
      delete root.dataset.print;
    }
  });
  const print = document.createElement("label");
  print.className = "option";
  print.append(paper, labels.paper);
  details.append(summary, choice, print);
  document.querySelector(".bar").append(details);
}

/** Identifies the current chapter or page in its navigation. */
function markCurrentPage() {
  const page = location.pathname.replace(/\/$/, "/index.html");
  for (const link of document.querySelectorAll("#guide-contents a, .site-links a")) {
    if (link.pathname === page) {
      link.setAttribute("aria-current", "page");
    }
  }
}

/** Gives a wide table a labelled, keyboard-scrollable viewport only when needed. */
function fitTables(labels) {
  for (const table of document.querySelectorAll("article table")) {
    const viewport = document.createElement("div");
    viewport.className = "table-viewport";
    table.replaceWith(viewport);
    viewport.append(table);
    const headings = [...table.querySelectorAll("thead th")].map((cell) => cell.textContent);
    const title = table.caption?.textContent || headings.join(", ") || labels.table;
    const observer = new ResizeObserver(() => {
      if (viewport.scrollWidth > viewport.clientWidth) {
        viewport.tabIndex = 0;
        viewport.setAttribute("role", "region");
        viewport.setAttribute("aria-label", title);
      } else {
        viewport.removeAttribute("tabindex");
        viewport.removeAttribute("role");
        viewport.removeAttribute("aria-label");
      }
    });
    observer.observe(viewport);
    observer.observe(table);
  }
}

const pageLabels = PAGE_LABELS[document.documentElement.lang];
addAppearance(pageLabels);
markCurrentPage();
fitTables(pageLabels);
