import type { JSX } from 'preact';

type P = { size?: number; class?: string };

const mk = (d: string) => (p: P): JSX.Element => (
  <svg
    class={p.class}
    viewBox="0 0 24 24"
    width={p.size ?? 24}
    height={p.size ?? 24}
    fill="none"
    stroke="currentColor"
    stroke-width="1.75"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
    dangerouslySetInnerHTML={{ __html: d }}
  />
);

export const IconPower = /* @__PURE__ */ mk('<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>');
export const IconSun = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/>');
export const IconMoon = /* @__PURE__ */ mk('<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/>');
export const IconStrip = /* @__PURE__ */ mk('<rect x="2" y="9" width="20" height="6" rx="3"/><path d="M6 12h.01M10 12h.01M14 12h.01M18 12h.01"/>');
export const IconPalette = /* @__PURE__ */ mk('<circle cx="13.5" cy="6.5" r="1"/><circle cx="17.5" cy="10.5" r="1"/><circle cx="8.5" cy="7.5" r="1"/><circle cx="6.5" cy="12.5" r="1"/><path d="M12 2a10 10 0 0 0 0 20c1.1 0 2-.9 2-2 0-.5-.2-1-.5-1.3-.3-.4-.5-.8-.5-1.3 0-1.1.9-2 2-2h2.4A5.6 5.6 0 0 0 22 9.8C22 5.5 17.5 2 12 2z"/>');
export const IconFan = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="2"/><path d="M12 10c-1-3-.5-7 2.5-7 2 0 2.5 2.5 1 4.5L12 10zM14 12c3-1 7-.5 7 2.5 0 2-2.5 2.5-4.5 1L14 12zM12 14c1 3 .5 7-2.5 7-2 0-2.5-2.5-1-4.5L12 14zM10 12c-3 1-7 .5-7-2.5 0-2 2.5-2.5 4.5-1L10 12z"/>');
export const IconThermometer = /* @__PURE__ */ mk('<path d="M14 14.76V3.5a2.5 2.5 0 0 0-5 0v11.26a4.5 4.5 0 1 0 5 0z"/>');
export const IconCpu = /* @__PURE__ */ mk('<rect x="5" y="5" width="14" height="14" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/>');
export const IconMemory = /* @__PURE__ */ mk('<rect x="2" y="7" width="20" height="10" rx="1.5"/><path d="M6 11v2M10 11v2M14 11v2M18 11v2M6 17v3M18 17v3"/>');
export const IconDisk = /* @__PURE__ */ mk('<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>');
export const IconBolt = /* @__PURE__ */ mk('<path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z"/>');
export const IconClock = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>');
export const IconHourglass = /* @__PURE__ */ mk('<path d="M6 2h12M6 22h12M7 2v4l5 6 5-6V2M7 22v-4l5-6 5 6v4"/>');
export const IconWarning = /* @__PURE__ */ mk('<path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/><path d="M12 9v4M12 17h.01"/>');
export const IconInfo = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="9"/><path d="M12 16v-5M12 8h.01"/>');
export const IconCheck = /* @__PURE__ */ mk('<path d="M20 6 9 17l-5-5"/>');
export const IconCheckc = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>');
export const IconClose = /* @__PURE__ */ mk('<path d="M18 6 6 18M6 6l12 12"/>');
export const IconPlus = /* @__PURE__ */ mk('<path d="M12 5v14M5 12h14"/>');
export const IconTrash = /* @__PURE__ */ mk('<path d="M3 6h18M8 6V4h8v2M6 6l1 14a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-14"/>');
export const IconPencil = /* @__PURE__ */ mk('<path d="M17 3a2.8 2.8 0 0 1 4 4L7.5 20.5 2 22l1.5-5.5L17 3z"/>');
export const IconPlay = /* @__PURE__ */ mk('<path d="M7 4v16l13-8L7 4z"/>');
export const IconChevr = /* @__PURE__ */ mk('<path d="m9 18 6-6-6-6"/>');
export const IconChevl = /* @__PURE__ */ mk('<path d="m15 18-6-6 6-6"/>');
export const IconChevd = /* @__PURE__ */ mk('<path d="m6 9 6 6 6-6"/>');
export const IconUp = /* @__PURE__ */ mk('<path d="M12 19V5M5 12l7-7 7 7"/>');
export const IconDown = /* @__PURE__ */ mk('<path d="M12 5v14M19 12l-7 7-7-7"/>');
export const IconUpload = /* @__PURE__ */ mk('<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M17 8l-5-5-5 5M12 3v12"/>');
export const IconDownload = /* @__PURE__ */ mk('<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>');
export const IconImage = /* @__PURE__ */ mk('<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-5-5L5 21"/>');
export const IconFilm = /* @__PURE__ */ mk('<rect x="2" y="3" width="20" height="18" rx="2"/><path d="M7 3v18M17 3v18M2 8h5M2 16h5M17 8h5M17 16h5M2 12h20"/>');
export const IconType = /* @__PURE__ */ mk('<path d="M4 7V4h16v3M9 20h6M12 4v16"/>');
export const IconGauge = /* @__PURE__ */ mk('<path d="m12 14 4-4"/><path d="M3.3 19a10 10 0 1 1 17.4 0"/>');
export const IconBar = /* @__PURE__ */ mk('<rect x="2" y="9" width="20" height="6" rx="3"/><path d="M5 12h8"/>');
export const IconChart = /* @__PURE__ */ mk('<path d="M3 3v18h18"/><path d="m7 15 4-4 3 3 6-7"/>');
export const IconBell = /* @__PURE__ */ mk('<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/>');
export const IconList = /* @__PURE__ */ mk('<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/>');
export const IconLayers = /* @__PURE__ */ mk('<path d="m12 2 10 5-10 5L2 7l10-5z"/><path d="m2 17 10 5 10-5M2 12l10 5 10-5"/>');
export const IconPulse = /* @__PURE__ */ mk('<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>');
export const IconGear = /* @__PURE__ */ mk('<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>');
export const IconRefresh = /* @__PURE__ */ mk('<path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/>');
export const IconWifi = /* @__PURE__ */ mk('<path d="M5 12.55a11 11 0 0 1 14.08 0M1.42 9a16 16 0 0 1 21.16 0M8.53 16.11a6 6 0 0 1 6.95 0M12 20h.01"/>');
export const IconWifioff = /* @__PURE__ */ mk('<path d="m2 2 20 20M8.5 16.1a6 6 0 0 1 7 0M5 12.6a11 11 0 0 1 5.2-2.4M19 12.6a11 11 0 0 0-2.2-1.4M1.4 9a16 16 0 0 1 4.7-2.9M10.7 5a16 16 0 0 1 11.9 4M12 20h.01"/>');
export const IconKey = /* @__PURE__ */ mk('<circle cx="7.5" cy="15.5" r="4.5"/><path d="m10.7 12.3 9.8-9.8M16 7l3 3M19 4l2 2"/>');
export const IconLock = /* @__PURE__ */ mk('<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>');
export const IconEye = /* @__PURE__ */ mk('<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>');
export const IconEyeoff = /* @__PURE__ */ mk('<path d="M9.9 4.24A10 10 0 0 1 12 4c6.5 0 10 7 10 7a17 17 0 0 1-2.16 3.19M6.6 6.6A17 17 0 0 0 2 12s3.5 7 10 7a9.7 9.7 0 0 0 5.4-1.6M14.1 14.1a3 3 0 1 1-4.2-4.2M2 2l20 20"/>');
export const IconCopy = /* @__PURE__ */ mk('<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>');
export const IconLink = /* @__PURE__ */ mk('<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/>');
export const IconReboot = /* @__PURE__ */ mk('<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/>');
export const IconShield = /* @__PURE__ */ mk('<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="m9 12 2 2 4-4"/>');
export const IconEthernet = /* @__PURE__ */ mk('<rect x="5" y="3" width="14" height="11" rx="2"/><path d="M9 14v3M12 14v3M15 14v3M9 7v3M12 7v3M15 7v3M5 17h14v4H5z"/>');
export const IconMatrix = /* @__PURE__ */ mk('<circle cx="6" cy="6" r="2"/><circle cx="12" cy="6" r="2"/><circle cx="18" cy="6" r="2"/><circle cx="6" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="18" cy="12" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="12" cy="18" r="2"/><circle cx="18" cy="18" r="2"/>');
export const IconGrip = /* @__PURE__ */ mk('<circle cx="9" cy="6" r="1"/><circle cx="15" cy="6" r="1"/><circle cx="9" cy="12" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="18" r="1"/><circle cx="15" cy="18" r="1"/>');
export const IconSkipBack = /* @__PURE__ */ mk('<path d="M6 5v14"/><path d="M19 5.5v13a.5.5 0 0 1-.8.4L9.4 12.4a.5.5 0 0 1 0-.8l8.8-6.5a.5.5 0 0 1 .8.4z"/>');
export const IconSkipForward = /* @__PURE__ */ mk('<path d="M18 5v14"/><path d="M5 5.5v13a.5.5 0 0 0 .8.4l8.8-6.5a.5.5 0 0 0 0-.8L5.8 5.1a.5.5 0 0 0-.8.4z"/>');
export const IconPause = /* @__PURE__ */ mk('<rect class="f" x="6" y="5" width="4" height="14" rx="1.2"/><rect class="f" x="14" y="5" width="4" height="14" rx="1.2"/>');
export const IconResume = /* @__PURE__ */ mk('<path class="f" d="M8 5.6v12.8a.6.6 0 0 0 .9.5l10.2-6.4a.6.6 0 0 0 0-1L8.9 5.1a.6.6 0 0 0-.9.5z"/>');
export const IconMinus = /* @__PURE__ */ mk('<path d="M6 12h12"/>');
