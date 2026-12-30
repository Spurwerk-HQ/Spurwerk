// SPDX-License-Identifier: MIT
// SPDX-FileCopyrightText: 2026 the Flieder UI contributors

'use strict';

/** Track confirmed input capabilities for one application root and its optional size picker. */
function fliederInput(root, picker) {
    const fine = matchMedia('(any-pointer: fine)');
    const coarse = matchMedia('(any-pointer: coarse)');
    let touched = false;

    function apply() {
        const touch = touched || (coarse.matches && navigator.maxTouchPoints > 0);
        const only = touch && !fine.matches;
        root.dataset.input = touch ? (only ? 'touch' : 'hybrid') : (fine.matches ? 'precise' : 'unknown');
        if (!picker) return;
        for (const option of picker.options) {
            option.disabled = option.value === 'touch' ? !touch : only && option.value !== 'automatic';
        }
        const choice = root.dataset.density ?? 'automatic';
        const option = Array.from(picker.options).find(item => item.value === choice);
        picker.value = option?.disabled ? (only ? 'touch' : 'comfortable') : option?.value ?? 'automatic';
    }

    function refresh() {
        touched = false;
        apply();
    }

    picker?.addEventListener('change', () => {
        root.dataset.density = picker.value;
    });
    root.addEventListener('pointerup', event => {
        if (!event.isTrusted || event.pointerType !== 'touch' || touched) return;
        touched = true;
        // Keep the tap on the target that received the press.
        requestAnimationFrame(apply);
    }, true);
    fine.addEventListener('change', apply);
    coarse.addEventListener('change', refresh);
    window.addEventListener('pageshow', refresh);
    window.addEventListener('focus', refresh);
    apply();
}
