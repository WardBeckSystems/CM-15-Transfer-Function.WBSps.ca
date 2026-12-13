/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CM-15 Transfer Function Analyser (DSP Modules Audit 2026-12-13, 2026|59, item 2.14;
 * XTM.WBSps.ca#137): what a path does, from the programme itself, to align delay towers and subs, check a path end to
 * end or time a remote. The DSP is this repo's rust/ (wbs-transfer-function), the keyed insert "CM-15" of
 * Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks): the RECEIVER is the MEASUREMENT (what comes out of the
 * path), the KEY the REFERENCE (what goes in). The audio passes through untouched.
 *
 *   10.00 MS 3.43 M  the red screen: the delay found (and how far sound goes in it)
 *   COH 0.99         the red screen: the mean coherence, 100 Hz … 10 kHz (1: all of the output comes from the input)
 *   the glass        TF: the magnitude (white, ±18 dB) with the coherence (dim, 0 … 1) above, the phase (±180°)
 *                    below; IR: the impulse response, from 16 samples before the delay
 *   TF · IR          one of two: what the glass shows
 *   AUTO             the white key: the delay finder runs (out: the delay found is held)
 *   AVG · CH         0.5 … 30 s of averaging · the channel of both flows
 *   RESET · RUN      start the averages and the finder again · running / frozen
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/scanalyzers-view.ts (SCANALYZERS
 * rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel (four modules) and its centre line, mm. Why: three curves need the room. */
const W = 4 * 55.49, C = W / 2;
/** The glass's drawing box (SVG units): the magnitude plot, the phase plot, the axis. */
const VW = 440, VH = 200, X0 = 30, X1 = 432, MY0 = 6, MY1 = 112, PY0 = 120, PY1 = 178;
/** The points of the curves: 120, 1/12 octave apart, point 68 on 1 kHz (the DSP's `points`). */
const POINTS = 120, P1K = 68;
const hzOf = (i: number) => 1000 * 2 ** ((i - P1K) / 12);
/** Gives the x of `hz` on the glass (20 Hz … 20 kHz, log). */
const xOf = (hz: number) => X0 + (Math.log10(hz / 20) / 3) * (X1 - X0);
/** The magnitude scale, dB, and the speed of sound (20 °C), m/s. */
const MAG = 18, C_AIR = 343;

/** The CM-15 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'delay', at: [C - 50, 187], w: 100 },
    { kind: 'html', key: 'coh', at: [C + 60, 187], w: 80 },
    { kind: 'html', key: 'glass', at: [C, 135], w: 214 },
    { kind: 'push', key: 'view', value: 0, label: 'TF (magnitude, coherence, phase)', at: [20, 66], d: 8, colour: 'white' },
    { kind: 'text', at: [20, 59], s: 'TF', size: 2.2 },
    { kind: 'push', key: 'view', value: 1, label: 'IR (the impulse response)', at: [34, 66], d: 8, colour: 'white' },
    { kind: 'text', at: [34, 59], s: 'IR', size: 2.2 },
    { kind: 'push', key: 'auto', label: 'AUTO (lit: the delay finder runs; out: the delay found is held)', at: [56, 66], d: 8, colour: 'white' },
    { kind: 'text', at: [56, 59], s: 'AUTO', size: 2 },
    { kind: 'knob', key: 'avg_s', label: 'AVG', at: [86, 64], d: 12, min: 0.5, max: 30, log: true, step: 0.5, unit: 's', ticks: 5, scale: [[0.5, '.5'], [3, '3'], [30, '30']] },
    { kind: 'text', at: [86, 51], s: 'AVG s', size: 2 },
    { kind: 'knob', key: 'ch', label: 'CH', at: [116, 64], d: 12, min: 1, max: 64, step: 1, unit: '', ticks: 4, scale: [[1, '1'], [32, '32'], [64, '64']] },
    { kind: 'text', at: [116, 51], s: 'CH', size: 2 },
    { kind: 'push', key: 'reset', label: 'RESET (the averages and the finder start again)', at: [146, 66], d: 8, colour: 'yellow' },
    { kind: 'text', at: [146, 59], s: 'RESET', size: 2 },
    { kind: 'led', label: 'RUN', at: [190, 72], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [190, 72], to: [190, 62] },
    { kind: 'push', key: 'insert', label: 'RUN (lit: measuring; out: frozen)', at: [190, 62], d: 9, colour: 'red' },
    { kind: 'text', at: [200, 58], s: 'RUN', size: 2.4 },
  ],
};

/** Draws the glass of the TF view: the grids and legends, and the empty curves. Why: `draw` only sets their points. */
function glassTf(): string {
  let g = '';
  for (const hz of [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000]) {
    const x = xOf(hz).toFixed(1);
    g += `<line class="tf-grid" x1="${x}" x2="${x}" y1="${MY0}" y2="${PY1}"/><text class="tf-hz" x="${x}" y="${VH - 8}">${hz >= 1000 ? `${hz / 1000}k` : hz}</text>`;
  }
  for (let d = -MAG; d <= MAG; d += 6) {
    const y = (MY0 + ((MAG - d) / (2 * MAG)) * (MY1 - MY0)).toFixed(1);
    g += `<line class="tf-grid${d === 0 ? ' tf-zero' : ''}" x1="${X0}" x2="${X1}" y1="${y}" y2="${y}"/><text class="tf-db" x="${X0 - 3}" y="${(+y + 2.5).toFixed(1)}">${d > 0 ? '+' : ''}${d}</text>`;
  }
  for (const p of [-180, 0, 180]) {
    const y = (PY0 + ((180 - p) / 360) * (PY1 - PY0)).toFixed(1);
    g += `<line class="tf-grid${p === 0 ? ' tf-zero' : ''}" x1="${X0}" x2="${X1}" y1="${y}" y2="${y}"/><text class="tf-db" x="${X0 - 3}" y="${(+y + 2.5).toFixed(1)}">${p}°</text>`;
  }
  return `<svg class="tf-glass" viewBox="0 0 ${VW} ${VH}" role="img" aria-label="transfer function: magnitude, coherence, phase">${g}`
    + `<polyline class="tf-coh" data-c="coh" points=""/><polyline class="tf-mag" data-c="mag" points=""/><g class="tf-ph" data-c="phase"></g></svg>`;
}

/** Draws the glass of the IR view: the time axis (ms after the delay) and the empty response. */
function glassIr(): string {
  return `<svg class="tf-glass" viewBox="0 0 ${VW} ${VH}" role="img" aria-label="impulse response"><line class="tf-grid tf-zero" x1="${X0}" x2="${X1}" y1="100" y2="100"/>`
    + `<text class="tf-db" x="${X0 - 3}" y="16">+1</text><text class="tf-db" x="${X0 - 3}" y="190">-1</text><polyline class="tf-mag" data-c="ir" points=""/>`
    + `<text class="tf-hz" x="${X0 + 16 * ((X1 - X0) / 128)}" y="${VH - 2}">the delay</text></svg>`;
}

/** Gives the delay as the screen shows it (10.00MS 3.4M), blank until found. */
const delayText = (m: Record<string, unknown> | null) => {
  const ms = m?.delay_ms;
  if (typeof ms !== 'number') return m && m.lamp ? 'FINDING' : '';
  const metres = (Math.abs(ms) / 1000) * C_AIR;
  return `${ms.toFixed(2)}MS ${metres >= 100 ? metres.toFixed(0) : metres.toFixed(1)}M`;
};

/** Makes a CM-15 face with id `id`. Why: the SCANALYZERS view puts one in its third rack. */
export function cm15(id: string, rackBreak = false): InsertFace {
  return {
    id, label: 'TRANSFER FUNCTION', groups: [], panel: PANEL, units: 4, rackBreak, keyed: true,
    keyDoes: 'the REFERENCE: what goes into the path (the RECEIVER is what comes out)',
    html: (s: Record<string, Setting>) => ({
      delay: dotName('', 14, 'tf-dm').replace('<span class="dm-name', '<span data-ir-screen="delay" data-ir-cols="14" class="dm-name'),
      coh: dotName('', 8, 'tf-dm').replace('<span class="dm-name', '<span data-ir-screen="coh" data-ir-cols="8" class="dm-name'),
      glass: +(s.view ?? 0) === 1 ? glassIr() : glassTf(),
    }),
    screens: (m) => ({ delay: delayText(m), coh: typeof m?.coh_mean === 'number' ? `COH ${m.coh_mean.toFixed(2)}` : '' }),
    draw: (mod, m) => {
      const svg = mod.querySelector<SVGSVGElement>('svg.tf-glass');
      if (!svg) return;
      const line = (c: string, pts: string) => { const e = svg.querySelector(`[data-c="${c}"]`); if (e && e.getAttribute('points') !== pts) e.setAttribute('points', pts); };
      const ir = m?.ir as number[] | undefined;
      if (svg.querySelector('[data-c="ir"]')) {
        const peak = Math.max(1e-9, ...(ir ?? []).map(Math.abs));
        line('ir', (ir ?? []).map((v, j) => `${(X0 + (j * (X1 - X0)) / 127).toFixed(1)},${(100 - (v / peak) * 88).toFixed(1)}`).join(' '));
        return;
      }
      const mag = (m?.mag as (number | null)[] | undefined) ?? [];
      const coh = (m?.coh as (number | null)[] | undefined) ?? [];
      const ph = (m?.phase as (number | null)[] | undefined) ?? [];
      const pts = (arr: (number | null)[], y: (v: number) => number) => Array.from({ length: POINTS }, (_, i) => arr[i])
        .map((v, i) => (typeof v === 'number' ? `${xOf(hzOf(i)).toFixed(1)},${y(v).toFixed(1)}` : '')).filter(Boolean).join(' ');
      line('mag', pts(mag, (v) => MY0 + ((MAG - Math.max(-MAG, Math.min(MAG, v))) / (2 * MAG)) * (MY1 - MY0)));
      line('coh', pts(coh, (v) => MY1 - v * (MY1 - MY0)));
      // the phase as dots (it wraps at ±180°; a line would cross the plot at each wrap)
      const g = svg.querySelector('[data-c="phase"]');
      if (g) g.innerHTML = Array.from({ length: POINTS }, (_, i) => ph[i]).map((v, i) => (typeof v === 'number' ? `<circle cx="${xOf(hzOf(i)).toFixed(1)}" cy="${(PY0 + ((180 - v) / 360) * (PY1 - PY0)).toFixed(1)}" r="1.1"/>` : '')).join('');
    },
  };
}
