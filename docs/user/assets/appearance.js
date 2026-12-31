// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

"use strict";

fliederInput(document.body);

document.querySelector(".appearance")?.addEventListener("keydown", (event) => {
  const menu = event.currentTarget;
  if (event.key === "Escape" && menu.open) {
    menu.open = false;
    menu.querySelector("summary").focus();
  }
});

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
function fitTables() {
  const label = document.documentElement.lang === "de" ? "Verschiebbare Tabelle" : "Scrollable table";
  for (const table of document.querySelectorAll("article table")) {
    const viewport = document.createElement("div");
    viewport.className = "table-viewport";
    table.replaceWith(viewport);
    viewport.append(table);
    const headings = [...table.querySelectorAll("thead th")].map((cell) => cell.textContent);
    const title = table.caption?.textContent || headings.join(", ") || label;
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

markCurrentPage();
fitTables();
