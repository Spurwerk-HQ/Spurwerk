// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

"use strict";

/** The index file that mdBook writes adds its data to this object. */
window.search = {};

/** The length from which a search term is looked up. */
const MIN_TERM_LENGTH = 2;
const NARROW_WINDOW = "(width < 48rem)";

/** Marks the current chapter in the list of chapters. */
function markCurrentChapter() {
  const page = location.pathname.split("/").pop() || "index.html";
  for (const link of document.querySelectorAll("#guide-contents a")) {
    if (link.getAttribute("href") === page) {
      link.setAttribute("aria-current", "page");
    }
  }
}

/** Lets the button show and hide the list of chapters; a narrow window begins without the list. */
function setUpContents() {
  const contents = document.getElementById("guide-contents");
  const toggle = document.getElementById("guide-contents-toggle");
  const show = (isShown) => {
    contents.hidden = !isShown;
    toggle.setAttribute("aria-expanded", String(isShown));
  };
  toggle.addEventListener("click", () => show(contents.hidden));
  show(!matchMedia(NARROW_WINDOW).matches);
  toggle.hidden = false;
}

/**
 * Finds the sections that contain every term.
 *
 * @param {string[]} terms In lower case.
 * @returns {{address: string, title: string}[]} Sections with a term in the title come first.
 */
function findSections(terms) {
  const { doc_urls: addresses, index } = window.search;
  const found = [];
  for (const section of Object.values(index.documentStore.docs)) {
    const title = section.title.toLowerCase();
    const text = `${title} ${section.body.toLowerCase()}`;
    if (terms.every((term) => text.includes(term))) {
      const isInTitle = terms.some((term) => title.includes(term));
      found.push({ address: addresses[section.id], title: section.title, isInTitle });
    }
  }
  return found.sort((one, other) => Number(other.isInTitle) - Number(one.isInTitle));
}

/** Shows the sections found while the reader types, in place of the chapter. */
function setUpSearch() {
  if (!window.search.index) {
    return;
  }
  const form = document.getElementById("guide-search");
  const field = document.getElementById("guide-search-text");
  const list = document.getElementById("guide-search-list");
  const status = document.getElementById("guide-search-status");
  const update = () => {
    const words = field.value.toLowerCase().split(/\s+/);
    const terms = words.filter((term) => term.length >= MIN_TERM_LENGTH);
    const isSearching = terms.length > 0;
    const found = isSearching ? findSections(terms) : [];
    list.replaceChildren(
      ...found.map(({ address, title }) => {
        const link = document.createElement("a");
        link.href = address;
        link.textContent = title;
        link.addEventListener("click", () => {
          field.value = "";
          update();
        });
        const item = document.createElement("li");
        item.append(link);
        return item;
      }),
    );
    document.getElementById("guide-search-results").hidden = !isSearching;
    document.getElementById("guide-search-none").hidden = found.length > 0;
    document.getElementById("guide-chapter").hidden = isSearching;
    status.textContent = isSearching ? `${status.dataset.count} ${found.length}` : "";
  };
  field.addEventListener("input", update);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    list.querySelector("a")?.focus();
  });
  form.hidden = false;
}

/** Lets the link to the other language keep the page and the section. */
function keepPlaceInOtherLanguage() {
  const link = document.getElementById("guide-other-language");
  link.addEventListener("click", () => {
    const page = window.location.pathname.split("/").pop() || "index.html";
    link.href = new URL(page + window.location.hash, link.href).href;
  });
}

markCurrentChapter();
setUpContents();
keepPlaceInOtherLanguage();
document.addEventListener("DOMContentLoaded", setUpSearch);
