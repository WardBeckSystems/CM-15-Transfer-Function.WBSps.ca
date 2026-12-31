/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CM-15 Transfer Function Analyser (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59,
 * item 2.14; XTM.WBSps.ca#137): what a path does, from the programme itself, to align delay towers and subs, check a
 * path end to end or time a remote. The DSP is this repository's rust/ (wbs-transfer-function), the keyed insert "CM-15" of
 * Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks): the RECEIVER is the MEASUREMENT (what comes out of the
 * path), the KEY the REFERENCE (what goes in). The audio passes through untouched.
 *
 *   `10.00 MS 3.43 M`  the red screen: the delay found (and how far sound goes in it)
 *   `COH 0.99`         the red screen: the mean coherence, 100 hertz … 10 kilohertz (1: all of the output comes from
 *                      the input)
 *   the glass          `TF` (transfer function): the magnitude (white, ±18 decibels) with the coherence (dim, 0 … 1)
 *                      above, the phase (±180°) below; `IR`: the impulse response, from 16 samples before the delay
 *   `TF · IR`          one of two: what the glass shows
 *   `AUTO`             the white key: the delay finder runs (out: the delay found is held)
 *   `AVG · CH`         0.5 … 30 seconds of averaging · the channel of both flows
 *   `RESET · RUN`      start the averages and the finder again · running / frozen
 *
 * Why a separate file: each module face has its own file. Used by: XTM (Ward-Beck XTM console) src/views/scanalyzers-view.ts (SCANALYZERS
 * rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel (four modules) and its centre line, in millimetres. Why: three curves need the room. */
const PANEL_WIDTH = 4 * 55.49, CENTRE = PANEL_WIDTH / 2;
/** The glass's drawing box (SVG (Scalable Vector Graphics) units): the magnitude plot, the phase plot, the axis. */
const VIEW_WIDTH = 440, VIEW_HEIGHT = 200, X0 = 30, X1 = 432, MY0 = 6, MY1 = 104, PY0 = 124, PY1 = 178;
/** The points of the curves: 120, 1/12 octave apart, point 68 on 1 kilohertz (the DSP's `points`). */
const POINTS = 120, POINT_AT_1_KILOHERTZ = 68;
const hertzOf = (pointIndex: number) => 1000 * 2 ** ((pointIndex - POINT_AT_1_KILOHERTZ) / 12);
/** Gives the horizontal position of `hertz` on the glass (20 hertz … 20 kilohertz, logarithmic). */
const horizontalOf = (hertz: number) => X0 + (Math.log10(hertz / 20) / 3) * (X1 - X0);
/** The magnitude scale in decibels, and the speed of sound (20 °C) in metres a second. */
const MAGNITUDE_RANGE = 18, SPEED_OF_SOUND = 343;

/** The CM-15 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'delay', at: [CENTRE - 50, 187], width: 100 },
    { kind: 'html', key: 'coh', at: [CENTRE + 60, 187], width: 80 },
    { kind: 'html', key: 'glass', at: [CENTRE, 126], width: 214 },
    { kind: 'push', key: 'view', value: 0, label: 'TF (magnitude, coherence, phase)', at: [20, 60], diameter: 8, colour: 'white' },
    { kind: 'text', at: [20, 53], text: 'TF', size: 2.2 },
    { kind: 'push', key: 'view', value: 1, label: 'IR (the impulse response)', at: [34, 60], diameter: 8, colour: 'white' },
    { kind: 'text', at: [34, 53], text: 'IR', size: 2.2 },
    { kind: 'push', key: 'auto', label: 'AUTO (lit: the delay finder runs; out: the delay found is held)', at: [56, 60], diameter: 8, colour: 'white' },
    { kind: 'text', at: [56, 53], text: 'AUTO', size: 2 },
    { kind: 'knob', key: 'avg_s', label: 'AVG', at: [86, 58], diameter: 12, minimum: 0.5, maximum: 30, log: true, step: 0.5, unit: 's', ticks: 5, scale: [[0.5, '.5'], [3, '3'], [30, '30']] },
    { kind: 'text', at: [86, 45], text: 'AVG s', size: 2 },
    { kind: 'knob', key: 'ch', label: 'CH', at: [116, 58], diameter: 12, minimum: 1, maximum: 64, step: 1, unit: '', ticks: 4, scale: [[1, '1'], [32, '32'], [64, '64']] },
    { kind: 'text', at: [116, 45], text: 'CH', size: 2 },
    { kind: 'push', key: 'reset', label: 'RESET (the averages and the finder start again)', at: [146, 60], diameter: 8, colour: 'yellow' },
    { kind: 'text', at: [146, 53], text: 'RESET', size: 2 },
    { kind: 'led', label: 'RUN', at: [190, 64], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [190, 64], to: [190, 54] },
    { kind: 'push', key: 'insert', label: 'RUN (lit: measuring; out: frozen)', at: [190, 54], diameter: 9, colour: 'red' },
    { kind: 'text', at: [200, 50], text: 'RUN', size: 2.4 },
  ],
};

/** Draws the glass of the transfer function view: the grids and legends, and the empty curves. Why: `draw` only sets their points. */
function glassTransferFunction(): string {
  let grid = '';
  for (const hertz of [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000]) {
    const horizontal = horizontalOf(hertz).toFixed(1);
    grid += `<line class="tf-grid" x1="${horizontal}" x2="${horizontal}" y1="${MY0}" y2="${PY1}"/><text class="tf-hz" x="${horizontal}" y="${VIEW_HEIGHT - 8}">${hertz >= 1000 ? `${hertz / 1000}k` : hertz}</text>`;
  }
  for (let decibels = -MAGNITUDE_RANGE; decibels <= MAGNITUDE_RANGE; decibels += 6) {
    const vertical = (MY0 + ((MAGNITUDE_RANGE - decibels) / (2 * MAGNITUDE_RANGE)) * (MY1 - MY0)).toFixed(1);
    grid += `<line class="tf-grid${decibels === 0 ? ' tf-zero' : ''}" x1="${X0}" x2="${X1}" y1="${vertical}" y2="${vertical}"/><text class="tf-db" x="${X0 - 3}" y="${(+vertical + 2.5).toFixed(1)}">${decibels > 0 ? '+' : ''}${decibels}</text>`;
  }
  for (const degrees of [-180, 0, 180]) {
    const vertical = (PY0 + ((180 - degrees) / 360) * (PY1 - PY0)).toFixed(1);
    grid += `<line class="tf-grid${degrees === 0 ? ' tf-zero' : ''}" x1="${X0}" x2="${X1}" y1="${vertical}" y2="${vertical}"/><text class="tf-db" x="${X0 - 3}" y="${(+vertical + 2.5).toFixed(1)}">${degrees}°</text>`;
  }
  return `<svg class="tf-glass" viewBox="0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}" role="img" aria-label="transfer function: magnitude, coherence, phase">${grid}`
    + `<polyline class="tf-coh" data-c="coh" points=""/><polyline class="tf-mag" data-c="mag" points=""/><g class="tf-ph" data-c="phase"></g></svg>`;
}

/** Draws the glass of the impulse response view: the time axis (milliseconds after the delay) and the empty response. */
function glassImpulseResponse(): string {
  return `<svg class="tf-glass" viewBox="0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}" role="img" aria-label="impulse response"><line class="tf-grid tf-zero" x1="${X0}" x2="${X1}" y1="100" y2="100"/>`
    + `<text class="tf-db" x="${X0 - 3}" y="16">+1</text><text class="tf-db" x="${X0 - 3}" y="190">-1</text><polyline class="tf-mag" data-c="ir" points=""/>`
    + `<text class="tf-hz" x="${X0 + 16 * ((X1 - X0) / 128)}" y="${VIEW_HEIGHT - 2}">the delay</text></svg>`;
}

/** Gives the delay as the screen shows it (`10.00MS 3.4M`), blank until found. */
const delayText = (meters: Record<string, unknown> | null) => {
  const milliseconds = meters?.delay_ms;
  if (typeof milliseconds !== 'number') return meters && meters.lamp ? 'FINDING' : '';
  const metres = (Math.abs(milliseconds) / 1000) * SPEED_OF_SOUND;
  return `${milliseconds.toFixed(2)}MS ${metres >= 100 ? metres.toFixed(0) : metres.toFixed(1)}M`;
};

/** Makes a CM-15 face with id `id`. Why: the SCANALYZERS view puts one in its third rack. */
export function cm15(id: string, rackBreak = false): InsertFace {
  return {
    id, label: 'TRANSFER FUNCTION', groups: [], panel: PANEL, units: 4, rackBreak, keyed: true,
    keyDoes: 'the REFERENCE: what goes into the path (the RECEIVER is what comes out)',
    html: (settings: Record<string, Setting>) => ({
      delay: dotName('', 14, 'tf-dm').replace('<span class="dm-name', '<span data-ir-screen="delay" data-ir-cols="14" class="dm-name'),
      coh: dotName('', 8, 'tf-dm').replace('<span class="dm-name', '<span data-ir-screen="coh" data-ir-cols="8" class="dm-name'),
      glass: +(settings.view ?? 0) === 1 ? glassImpulseResponse() : glassTransferFunction(),
    }),
    screens: (meters) => ({ delay: delayText(meters), coh: typeof meters?.coh_mean === 'number' ? `COH ${meters.coh_mean.toFixed(2)}` : '' }),
    draw: (moduleElement, meters) => {
      const svg = moduleElement.querySelector<SVGSVGElement>('svg.tf-glass');
      if (!svg) return;
      const line = (curve: string, points: string) => { const element = svg.querySelector(`[data-c="${curve}"]`); if (element && element.getAttribute('points') !== points) element.setAttribute('points', points); };
      const impulseResponse = meters?.ir as number[] | undefined;
      if (svg.querySelector('[data-c="ir"]')) {
        const peak = Math.max(1e-9, ...(impulseResponse ?? []).map(Math.abs));
        line('ir', (impulseResponse ?? []).map((sample, sampleIndex) => `${(X0 + (sampleIndex * (X1 - X0)) / 127).toFixed(1)},${(100 - (sample / peak) * 88).toFixed(1)}`).join(' '));
        return;
      }
      const magnitude = (meters?.mag as (number | null)[] | undefined) ?? [];
      const coherence = (meters?.coh as (number | null)[] | undefined) ?? [];
      const phase = (meters?.phase as (number | null)[] | undefined) ?? [];
      const pointList = (values: (number | null)[], verticalOf: (level: number) => number) => Array.from({ length: POINTS }, (_, pointIndex) => values[pointIndex])
        .map((value, pointIndex) => (typeof value === 'number' ? `${horizontalOf(hertzOf(pointIndex)).toFixed(1)},${verticalOf(value).toFixed(1)}` : '')).filter(Boolean).join(' ');
      line('mag', pointList(magnitude, (decibels) => MY0 + ((MAGNITUDE_RANGE - Math.max(-MAGNITUDE_RANGE, Math.min(MAGNITUDE_RANGE, decibels))) / (2 * MAGNITUDE_RANGE)) * (MY1 - MY0)));
      line('coh', pointList(coherence, (coherenceValue) => MY1 - coherenceValue * (MY1 - MY0)));
      // the phase as dots (it wraps at ±180°; a line would cross the plot at each wrap)
      const phaseGroup = svg.querySelector('[data-c="phase"]');
      if (phaseGroup) phaseGroup.innerHTML = Array.from({ length: POINTS }, (_, pointIndex) => phase[pointIndex]).map((degrees, pointIndex) => (typeof degrees === 'number' ? `<circle cx="${horizontalOf(hertzOf(pointIndex)).toFixed(1)}" cy="${(PY0 + ((180 - degrees) / 360) * (PY1 - PY0)).toFixed(1)}" r="1.1"/>` : '')).join('');
    },
  };
}
