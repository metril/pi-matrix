/* Oasis, twelve weathers, nobody there. The water is the hero: a deep spring pool between date palms, at the foot of a wind-carved sandstone cliff.
   A thin fall springs from a green crack above a hollow in the rock, light nets play on the hollow's ceiling, and behind it all stands one huge dune whose
   crest smokes. The land is painted once into maps (material, a shade for each hour, thresholds for snow, hail, slush, flood, green); every frame builds one
   palette and sends it through them. The pool mirrors the finished picture above it, broken by cycling ripples. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function ramp(t) { return t.split(' ').map(function (h) { return C('#' + h); }); }
/* materials: z far away; six shades dark to light by day (d), dusk (u), night (n); w wet sand by day */
var MT = [null,
  { z: 0.75, d: 'e0a0a8 eab0a4 f4c4a4 fad4ac fee2bc fff0d4', u: '8c4c84 a05888 c06c88 e48c80 ffb080 ffd4a0', n: '28387c 304690 3c58a4 5070b8 6c90d0 90b4e8' },          /* 1 far dunes */
  { z: 0.4, d: 'd87c90 e48c88 f0a080 fab878 ffcc88 ffe4b0', u: '6c3474 883c7c b05080 dc6c70 ff9864 ffcc88', n: '1c2c6c 263a80 345098 4c6cb4 7098d4 a4c8f4' },           /* 2 middle dune */
  { z: 0.2, d: 'b45c8c cc6c84 e4847c f8a660 ffc06c ffe4a8', u: '4c2468 642c74 8c3c80 d86068 ff9450 ffd48c', n: '141f58 1c2c70 2a448c 4868b0 7098d4 b4d8fc', w: '94587c a86478 bc7470 cc8868 dc9c74 ecbc94' }, /* 3 the great dune */
  { z: 0, d: 'd07c80 e09478 f0ac74 fac47c ffd48c ffe8b4', u: '5c306c 78387c 9c4c84 c4687c ec8c74 ffbc84', n: '1a2860 243878 345094 4a6cb0 709cd4 a8ccf4', w: '9c6078 ac7074 bc8074 cc9478 dca884 ecc4a0' },   /* 4 sand near us */
  { z: 0.12, d: 'a45478 c06874 dc7c68 f09460 fcb06c ffd498', u: '5c1c54 8c2858 c03c4c ec5840 ff8848 ffc474', n: '181c50 242c6c 343f88 4c5ca8 7484cc a8b8f0', w: '7c4c74 905c78 a86c74 bc8070 cc9478 e0b494' }, /* 5 sandstone */
  { z: 0.12, d: '90508c a45c8c b86c84 d08478 e8a47c fcc894', u: '401850 5c2060 80305c b04458 dc6850 ff9c5c', n: '10143c 181e54 24306c 34488c 5070b4 80a4e0', w: '704878 805480 906480 a8787c c09080 d8b098' }, /* 6 inside the hollow */
  { z: 0, d: '207c5c 309858 50b44c 80cc50 b8e468 e4f89c', u: '2c3058 3c4c60 5c6c58 90844c d0a854 ffdc80', n: '102c50 18405c 245c6c 3c8080 6cb49c a8e4c4' },              /* 7 green */
  { z: 0.05, d: 'a8607c c47878 dc9478 f0b080 fcc890 ffe4b8', u: '4c2458 6c3060 984058 c85c54 f48c5c ffc484', n: '1a2254 263470 384c8c 5470ac 80a0d4 b4d0f4', w: '785470 8c6478 a0787c b48c84 c8a490 dcc0a8' }, /* 8 boulders */
  { z: 0.03, d: 'a4bce8 bcd0f2 d4e2fa e6f0fe f6faff ffffff', u: '7c5c9c 9c70a8 c088ac e8a4a8 ffc8b0 ffe8cc', n: '3c5090 5068a8 6c88c4 8cacdc b4d0f4 e0f0ff' },          /* 9 snow */
  { z: 0.03, d: '94a4b0 a6b6bf b8c6cc ccd8da e0e8e8 f2f6f4', u: '605c74 787084 948890 b4a498 d4c4a8 ece0c0', n: '34445c 445870 587088 7490a4 98b4c4 c0d8e0' },          /* 10 slush */
  { z: 0.03, d: '9cc0d8 b8d8e8 d0ecf4 e4f8fc f4ffff ffffff', u: '64688c 8480a0 aca0b0 d8c4b4 fce4c0 fff8e0', n: '386090 4c7cac 6ca0cc 94c8e8 bce8fc e8ffff' },          /* 11 hail */
  { z: 0, d: '0c7094 1488a8 28a8b0 54c8bc 9ce8d0 f4fff0', u: '2c2868 40387c 64488c a45c80 f09078 ffe0a8', n: '0c1f58 143470 1c5090 3478b0 78b8e0 dcf4ff' },             /* 12 the pool */
  { z: 0.05, d: '8c5c74 a87474 c48c78 dca884 f0c498 ffe0b8', u: '40204c 5c2c54 88405c c4605c fc9464 ffcc8c', n: '18204c 243064 38487c 54689c 84a0d0 b8d4f4' },           /* 13 palm trunk */
  { z: 0.05, d: '1c7064 2c8c54 48ac48 78cc4c b4e464 e8f8a4', u: '34285c 4c405c 68604c a08448 e8b450 ffe07c', n: '102850 183c5c 245868 408078 74b494 bcf0cc' },           /* 14 fronds */
  { z: 0, d: 'c84c38 e06c30 f48c30 ffac38 ffc850 ffe078', u: '80284c a83c40 d05c34 f48438 ffb048 ffd86c', n: '4c3c64 645070 806878 a48880 c8ac90 e8d0a8' },             /* 15 dates */
  { z: 0.03, d: '50a8c8 74c4d8 9cdce4 c4f0ec e4fcf4 ffffff', u: '803c70 a85478 d47878 f8a080 ffcc98 fff0c8', n: '3460a0 4c84c0 6ca8dc 98ccf4 c4e8ff f0ffff' },           /* 16 falling water */
  { z: 0, d: 'a05c4c b87454 d08c5c e4a878 f4cca0 fff0d8', u: '583050 744058 985860 bc7868 e0a07c fcd0a4', n: '282c50 383f64 50587c 6c7898 94a4c0 c4d4e8' },              /* 17 flood water */
  { z: 0, d: 'e83c78 ff6c90 ffb0c0 a05cd8 ffd838 ffffff', u: 'a82c6c d8507c f890a0 7c4cb8 f8b83c ffe8d0', n: '7c4c9c a070c0 c8a0e0 6060c0 b0b8b0 e0ecff' }];           /* 18 flowers */
/* the pool has colours of its own in every weather: deep, middle, light, by day, dusk and night */
var WC = {
  clear: ['0c70b0 20b4c0 c8fff0', '141c68 3454bc ffd0a0', '0c2068 2060a8 d0f0ff'],
  partly: ['1438a8 2c78dc c4ecff', '0c3c60 2c7c94 ffecb0', '281c68 5450b0 dcd4ff'],
  windy: ['08809c 38ccb0 f4fff4', '0c3450 1c7088 ffe0b4', '043c4c 188084 ccfff0'],
  cloudy: ['7c88a4 a8b0c4 e4e4ec', '2c3868 5474ac dccce0', '1c2848 3c4c78 90a4cc'],
  fog: ['88b8bc b4d8d4 f4fcf4', '6c6490 a898b8 ffe8d4', '3c6c8c 78a8c0 d8f4ff'],
  rain: ['0c7060 28a078 a8f0c8', '0c4440 2c7c60 c8e8a0', '043c3c 106c5c 90e8c0'],
  downpour: ['8c5044 b87850 f4d8ac', '3c2c50 6c5474 e4b0b4', '2c2048 584874 b8a8dc'],
  hail: ['1c98b8 78d8e0 ffffff', '0c4068 4088a4 fff0c4', '0c5080 3c9cc4 e8ffff'],
  sleet: ['4c5c6c 748490 ccd8dc', '28343c 50606c d0ccb0', '0c2030 2c5064 a8c8c8'],
  snow: ['0c3c88 1c68b8 d8f0ff', '1c3490 4470cc ffdcd8', '081c70 1c4cac d8f0ff'],
  lightning: ['3c2c98 6c5ce0 ecd8ff', '14145c 3c44b0 ffb890', '080c40 1c4498 d8c0ff'],
  storm: ['5c7078 8c9c90 f4e4b4', '283050 54587c f0b890', '24304c 4c5c78 b0b4c4']
};
for (var q1 in WC) WC[q1] = WC[q1].map(ramp);
var MN = MT.length, NM = MN * 6;
MT.forEach(function (m) { if (m) { ['d', 'u', 'n', 'w'].forEach(function (q) { if (m[q]) m[q] = ramp(m[q]); }); m.h = [m.d, m.u, m.n]; } });
/* numbers of each weather: v fall, xf falls over the cliff top, bl wind, sm sand smoke, fg fog, hz haze, oc overcast, ms sand wall, th far cloud, gr green and flowers,
   wt wet sand, su direct light, sn snow, ha hail, sl slush, fl flood, sh cloud shadows, rn hl st fk what falls, rf mirror, cp chop, ps steam */
var NUM = {
  clear: { v: 0.5, bl: 0.12, sm: 0.42, su: 1, rf: 0.5, cp: 0.4, gl: 1 },
  partly: { v: 0.5, bl: 0.2, sm: 0.3, su: 0.95, sh: 1, rf: 0.42, cp: 0.55, gr: 0.1, gl: 0.6 },
  windy: { v: 0.3, bl: 1, sm: 1, su: 1, rf: 0.22, cp: 1, fl: -0.18, wc: 1 },
  cloudy: { v: 0.55, bl: 0.05, sm: 0.06, oc: 0.9, rf: 0.86, cp: 0.12 },
  fog: { v: 0.5, bl: 0.02, fg: 1, su: 0.45, rf: 0.25, cp: 0.05 },
  rain: { v: 0.8, xf: 0.3, bl: 0.1, oc: 1, gr: 1, wt: 1, rn: 0.5, rf: 0.3, cp: 0.35, fl: 0.34, hz: 0.12 },
  downpour: { v: 1.25, xf: 1, bl: 0.18, oc: 0.85, gr: 0.62, wt: 1, rn: 1, rf: 0.1, cp: 0.7, fl: 1, hz: 0.4 },
  hail: { v: 0.6, xf: 0.12, bl: 0.2, oc: 0.35, su: 0.7, hl: 1, ha: 1, wt: 0.25, rf: 0.36, cp: 0.6, hf: 1, fl: 0.08 },
  sleet: { v: 0.62, xf: 0.2, bl: 0.25, oc: 1, st: 1, sl: 1, wt: 0.85, rf: 0.4, cp: 0.4, hz: 0.25, fl: 0.18, sf: 1 },
  snow: { v: 0.5, bl: 0.1, sm: 0.08, oc: 0.25, su: 0.75, fk: 1, sn: 1, rf: 0.5, cp: 0.2, ps: 1, fl: -0.12, ic: 1 },
  lightning: { v: 0, bl: 0.03, sm: 0.1, th: 1, su: 0.7, rf: 0.8, cp: 0.03, fl: -0.6 },
  storm: { v: 0.25, bl: 1.15, sm: 1, ms: 1, su: 0.3, rf: 0.2, cp: 1.1, hz: 0.3, fl: -0.32, sk: 1, wc: 0.5 }
};
var KEYS = ['v', 'xf', 'bl', 'sm', 'fg', 'hz', 'oc', 'ms', 'th', 'su', 'sh', 'rn', 'hl', 'st', 'fk', 'rf', 'cp', 'ps', 'sk', 'sf', 'hf', 'gl', 'wc', 'ic', 'gr', 'wt', 'sn', 'ha', 'sl', 'fl'], SLOW = ['gr', 'wt', 'sn', 'ha', 'sl', 'fl', 'v', 'xf'], UP = [14, 8, 15, 13, 12, 9, 8, 8], DN = [55, 26, 24, 16, 14, 14, 9, 7];
/* light of each weather by day, dusk, night: sky top, middle, foot | dark end, light end of the wash | air | cloud dark, cloud lit | how strong the wash is */
var LT = {
  clear: ['2c98ec 74c8f4 f8ecd0 b06090 fff0cc f0e0d0 c0d4f0 ffffff 0', '38307c b8589c ffc088 4c2468 ffc080 f09c80 7c3c80 ffb080 0', '08144c 182c78 4470b4 182860 b8d8ff 4468ac 26387c 6880c0 0'],
  partly: ['1c80e4 5cb0f4 d8f0f8 7864b0 fff8d8 d4e4f4 90b0e0 ffffff .12', '1c5088 68a8ac ffe4a0 38407c ffe4a0 d8c8a0 5c5888 ffd898 .34', '1a1450 40388c 8878c0 281c60 e0d0ff 7c70bc 504c9c b0a8ec .3'],
  windy: ['1070dc 48a4f0 fce4a4 c86850 fff0a0 fce0a4 c0dcf8 ffffff .22', '782844 e0582c ffc05c 6c1c50 ffa850 f87c54 b83c3c ffc070 .22', '04283c 0c5460 50a49c 103850 b8f8e4 48948c 185450 74b8ac .42'],
  cloudy: ['a4acc8 bcc2d8 dcd8dc 9484a8 f4e8e0 d4d0dc 98a0c0 d8dcea .62', '504c74 88708c e4a898 584874 ecbca4 a8849c 5c5478 b490a0 .6', '1c2444 30395c 5c688c 26305c a4b4d8 586488 283050 505c80 .5'],
  fog: ['a8c8e4 d4dce4 fcecd8 a4a0c0 fff4e4 f2ece8 c0ccd8 eceff2 .4', '5c6ca4 d898a0 ffd494 78588c ffdca8 f8bc98 a88898 fcd0a8 .3', '10245c 2c5088 78a8c8 243c70 d0ecff 88b0d0 3c5068 98b8cc .3'],
  rain: ['74809c 8c9cb4 b0bccc 685c84 e4d8d4 a8b0c0 646e8c a0acc0 .3', '2c4458 507078 a8b8a0 344060 d0c4a0 6c8c90 2c4454 6c8c8c .5', '0a2030 143c4c 34707c 14384c 98d4d0 3c7480 0c2834 2c5c68 .5'],
  downpour: ['5c6480 767e98 9c9cac 6c5878 d8c8c4 9ca0b0 4c5472 8088a0 .35', '282450 484078 8c7ca4 382c64 c0a4c4 746898 241f48 605890 .55', '0a0c28 181c48 3c4480 1c2050 a0b0e8 485090 0c1030 3c4480 .5'],
  hail: ['3c84b0 88c4d4 f0f8e8 7c74a0 fffcec d8ecec 5c8cac e8f8f4 .32', '1c3454 58788c ffd898 3c446c ffe0b0 c4bca4 30445c d0b894 .45', '0a2848 1c5480 60accc 1c3c74 c0f0ff 5c9cc0 143858 5ca0c0 .4'],
  sleet: ['848e9c 9ca6b0 bcc2c4 78748c dcdcd8 b4bcc4 727e8e aab6c0 .66', '3c4454 646870 b8b094 484860 ccc4ac 949890 363e48 84887c .7', '141c24 283840 547074 243844 acc8cc 5c7880 18242c 48626c .68'],
  snow: ['6ca4dc a4c8ec e8f0f8 8c7cb4 fff4f0 dce8f4 a8c0e0 f4f9ff .2', '34489c 8c80c4 fcc4c4 54489c ffd4cc b8acd8 5c68b0 f8c8d4 .35', '0c1a58 1c3c90 588cd0 1c3078 d0e8ff 6090d0 2c4890 84a8e4 .25'],
  lightning: ['6c68e8 b8a0f8 ffdcc8 88509c ffe8dc dcc0ec 6458b0 d8ccf8 .28', '2c1854 a8406c ffa870 48205c ffb488 a05c84 3c2464 d88490 .3', '0c0820 28184c 7050a0 2c1c60 ccb0ff 604490 241a54 8474c8 .5'],
  storm: ['f0cc98 fbe2b0 fff2cc a45868 ffe0a4 f4c48c ac5060 ec9c70 .42', 'a03c4c f0744c ffc870 501c4c f89458 c8604c 4c1c48 d06850 .42', '24305c 485c8c 90a4b8 1c2448 b8c4d0 687898 2c2848 7c7088 .45']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { l = l.split(' '); var o = l.slice(0, 8).map(function (h) { return C('#' + h.slice(0, 6)); }); var g = +l[8]; o.push([g, g, g]); return o; });

/* ================= the place ================= */
var G = null, YL = 45;
function farTop(x) { return 32 - 2.6 * Math.sin((x + 8) * 0.055) - 1.4 * Math.sin(x * 0.13 + 2); }
function midTop(x) { var u = x - 80; return u < 0 ? 28.5 + 13 * Math.pow(-u / 44, 1.25) : 28.5 + 9 * Math.pow(u / 26, 1.1); }
function duneTop(x) { return x < 27 ? 20 + 14 * Math.pow((27 - x) / 30, 1.3) : 20 + 24 * Math.pow((x - 27) / 50, 0.88); }
/* the crest that comes down towards us in an S and parts the sunlit face from the slip face */
function crestX(y) { var u = (y - 20) / 24; return 27 - 5 * u + 4.6 * Math.sin(u * TAU) * Math.min(1, u * 3 + 0.3); }
function cliffL(y) { var a = 91.5 - (y - 10) * 0.05; a += 2.8 * Math.sin(y * 0.4 + 0.9) * smooth01(y, 9, 18) - 6 * smooth01(y, 33, 46); return a; }
function cliffT(x) { return x < 99 ? 9.4 - 2.6 * smooth01(x, 90, 97) : 6.8 + 0.7 * Math.sin((x - 100) * 0.16); }
/* the hollow: a wide low arch with a ragged ceiling */
function holT(x) { var u = (x - 109) / 18; return Math.abs(u) >= 1 ? 99 : 46.5 - 20.5 * Math.pow(1 - Math.pow(Math.abs(u), 2.3), 0.62) + 0.8 * Math.sin(x * 0.9); }
function back(x) { return x < 56 ? 50.5 - 5.4 * smooth01(x, 31, 56) + 0.4 * Math.sin(x * 0.7) : x < 88 ? 45 + 0.7 * Math.sin(x * 0.33) : 46.4; }
function front(x) { return x < 33 ? 0 : 50.8 + 12.4 * Math.pow(smooth01(x, 30, 76), 0.75) - (x > 98 ? (x - 98) * 0.16 : 0) + 0.5 * Math.sin(x * 0.37); }
function tile(fn, sx, sy, o) { var t = new Float32Array(256 * 64), x, y, a, b; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { a = smooth01(x / 256, 0.75, 1); b = smooth01(y / 64, 0.7, 1); t[y * 256 + x] = (fn(x * sx, y * sy + o) * (1 - a) + fn((x - 256) * sx, y * sy + o) * a) * (1 - b) + (fn(x * sx, (y - 64) * sy + o) * (1 - a) + fn((x - 256) * sx, (y - 64) * sy + o) * a) * b; } return t; }
function build() {
  var x, y, i, h, a, b, d, u, v, n, r, m = new Uint8Array(NP), S = [new Uint8Array(NP), new Uint8Array(NP), new Uint8Array(NP)], t, ft, mt, dt, ht, e, lay;
  function nines() { return new Float32Array(NP).fill(9); }
  G = { m: m, S: S, z: new Float32Array(NP), sn: nines(), ha: nines(), sl: nines(), gr: nines(), wd: nines(), wt: nines(), gm: new Uint8Array(NP), gs: new Uint8Array(NP), pp: new Float32Array(NP), pb: new Float32Array(NP), pa: new Float32Array(NP), hol: [], rip: new Uint8Array(NP),
    nb: tile(wfbm, 0.075, 0.13, 7), st: tile(wfbm, 0.022, 0.17, 3), ds: tile(wfbm, 0.05, 0.1, 21), tx: new Float32Array(128 * 64), bw: null, yl: new Float32Array(W), ct: new Float32Array(W) };
  /* light on the billows of the sand wall: height of a rolling surface against itself, a step up and to the right */
  t = tile(function (p, q) { return wnoise(p, q) * 0.62 + wnoise(p * 2.1 + 4.3, q * 2.1 + 1.7) * 0.38; }, 0.062, 0.1, 40); G.bw = new Float32Array(256 * 64); for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) G.bw[y * 256 + x] = (t[y * 256 + x] - t[((y + 61) & 63) * 256 + ((x + (y & 1)) & 255)]) * 9.5;
  for (y = 0; y < 128; y++) for (x = 0; x < 64; x++) { b = smooth01(y / 128, 0.75, 1); a = hsh(x * 3.3) * 40; G.tx[y * 64 + x] = clamp((wnoise(x * 1.7, y * 0.12 + a) * (1 - b) + wnoise(x * 1.7, (y - 128) * 0.12 + a) * b - 0.5) * 1.4 + 0.5, 0, 1); }
  for (x = 0; x < W; x++) { G.yl[x] = x < 76 ? back(x) : 45.2 + 0.9 * smooth01(x, 76, 104); G.ct[x] = Math.min(duneTop(x), midTop(x)); }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; h = 0; v = 0; u = 0; n = 0; ft = farTop(x); mt = midTop(x); dt = duneTop(x);
    if (y >= ft) { h = 1; d = y - ft; e = Math.sin((x + 8) * 0.055 + 0.6); v = d < 1 ? 5 : e > 0 ? 3 : 4; u = d < 1 ? 5 : e > 0 ? 1 : 2; n = d < 1 ? 5 : e > 0 ? 3 : 1; }
    if (y >= mt && x > 34) { h = 2; d = y - mt; a = x - 80 - d * 0.85 + 2.5 * Math.sin(d * 0.3); if (d < 1) { v = 5; u = 5; n = 5; } else if (a < 0) { v = d < 6 ? 4 : 3; u = d < 5 ? 4 : d < 10 ? 3 : 2; n = 2; } else { v = d < 4 ? 1 : 2; u = 1; n = d < 6 ? 4 : 3; } }
    if (y >= dt && x < 80) { h = 3; d = y - dt; a = x - crestX(y); /* gold on the left, violet slip face on the right */
      if (a < 0) { v = 4; if (d > 6 && a < -11) v = 3; u = d < 8 ? 4 : 3; if (d > 15) u = 2; n = d > 9 ? 1 : 2; if (a > -1.5) { v = 5; u = y < 38 ? 5 : 4; n = y < 38 ? 5 : 3; } else if (m1(y + 2.2 * Math.sin(x * 0.13) + x * 0.2, 5) < 1 && d > 3) { v--; u--; } }
      else { /* the slip face falls away in long soft folds and pales towards its foot */
        r = a * 0.55 + (y - 20) * 0.5 + 2.2 * Math.sin(a * 0.11 + y * 0.16) + 1.2 * (wnoise(x * 0.09, y * 0.3 + 7) - 0.5); v = r < 9 ? 0 : 1; u = r < 13 ? 0 : 1; n = r < 9 ? 4 : r < 19 ? 3 : 2; t = 43.4 - y + 1.6 * Math.sin(x * 0.19) + 1.8 * (wnoise(x * 0.14, 3) - 0.5); if (t < 5) { v = 1; u = 1; } if (t < 3) { v = 2; u = 1; n = 3; } if (t < 1.4) v = 3; }
      if (d < 1) { v = 5; u = 5; n = 5; } }
    /* the sand near us, with long wind ripples */
    a = x < 40 ? 43.5 + 1.2 * Math.sin(x * 0.12) : 42.6 + (x > 60 ? 1 : 0); if (y >= a && !(y < 45 && x > 84)) { h = 4; r = m1(y * 1.0 + 1.9 * Math.sin(x * 0.085 + y * 0.12) + 0.05 * x + 1.5 * wnoise(x * 0.05, y * 0.1), 4) + (wnoise(x * 0.13, y * 0.35 + 3) < 0.4 ? 1 : 0); v = r < 1 ? 5 : r < 3 ? 4 : 3; u = r < 1 ? 3 : y > 53 ? 1 : 2; n = r < 1 ? 4 : r < 3 ? 3 : 2; if (y < a + 1) { v = 5; u = 3; n = 4; } G.rip[i] = r < 1 ? 1 : r < 3 ? 2 : 3; }
    /* the cliff: broad ledges, each carved back under the next, tall flutes of shadow */
    if (y >= cliffT(x) && x >= cliffL(y) && y < 62) {
      t = holT(x); if (y >= t && x > 91) { h = 6; d = y - t; a = (y + 1.6 * Math.sin(x * 0.17)); v = d < 1.5 ? 0 : d < 5 ? 1 : 2; if (d > 5 && m1(a, 5) < 1) v = 1; if (d > 5 && m1(a, 5) >= 4) v = 3; if (x > 120) v = Math.max(0, v - 1); u = d < 3 ? 0 : v; n = d < 4 ? 0 : v > 1 ? v - 1 : 0; G.hol.push(i); }
      else { h = 5; a = y + 1.5 * Math.sin(x * 0.11 + 1) + 0.9 * Math.sin(x * 0.31); lay = Math.floor(a / 7); d = a - lay * 7; e = m1(d * 1.6 + x * (lay & 1 ? 0.34 : -0.28) + lay * 3, 9); b = x - cliffL(y);
        v = d < 1.1 ? 5 : d < 5.4 ? 4 : 2; if (e < 1.1 && d > 1.1 && d < 5.4) v = 3; if (Math.abs(x - 101 - Math.sin(y * 0.3)) < 1.2 && y < 21 || Math.abs(x - 117.5 + 0.8 * Math.sin(y * 0.25)) < 1.4 && y < 27) v = Math.max(2, v - 1); if (b < 2) v = 5; if (b > 22) v = Math.min(4, v); if (y < cliffT(x) + 1.2) v = 5;
        u = v; if (y > 33 - (x - 94) * 0.1 && b > 0) u = Math.max(0, v - 3); else if (y > 31.5 - (x - 94) * 0.1) u = Math.max(0, v - 1);
        n = b < 1.6 ? 5 : d < 1.1 ? 4 : d < 5.4 ? (b < 10 ? 3 : 2) : 1; if (e < 1.1 && d > 1.1 && d < 5.4) n = Math.max(1, n - 1); if (y < cliffT(x) + 1.2) n = 5;
        if (y > t - 2.2 && x > 91) { v = Math.min(v, 3); } } }
    m[i] = h; S[0][i] = v; S[1][i] = u; S[2][i] = n;
  }
  /* boulders: fallen blocks at the foot of the cliff and in front */
  [[88, 48.5, 5, 5.5, 1], [96, 48.8, 3.5, 2.8, 2], [124, 50, 6, 6.5, 3], [121, 63.5, 9, 7.5, 4], [109, 64, 6, 4, 5], [47, 47.5, 3, 2.6, 6]].forEach(function (q) { for (x = Math.floor(q[0] - q[2]); x <= q[0] + q[2]; x++) { var uu = (x - q[0]) / q[2], tp = q[1] - q[3] * Math.pow(Math.max(0, 1 - Math.pow(Math.abs(uu + 0.15), 2.6)), 0.5) * (0.84 + 0.26 * wnoise(x * 0.4, q[4] * 7)), y2, f, s0; for (y2 = Math.round(tp); y2 < q[1] && y2 < H; y2++) { if (x < 0 || x > 127) continue; f = (y2 - tp) / q[3]; s0 = f < 0.22 ? 5 : f < 0.55 ? (uu < 0.1 ? 4 : 2) : uu < -0.35 ? 3 : 1; i = y2 * W + x; m[i] = 8; S[0][i] = s0; S[1][i] = q[1] > 55 ? Math.max(0, s0 - 1) : uu < 0 ? s0 : Math.max(0, s0 - 2); S[2][i] = f < 0.22 ? 5 : uu < 0.2 ? 3 : 1; } } });
  /* water: always there (0), or only in flood; and the way of the wadi */
  for (y = 43; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; a = back(x); b = front(x); if (m[i] === 8 && y > 40 && !(x > 91 && x < 100)) { if (x > 100 && y > 55) continue; if (y < a + 2.5) continue; }
    if (x >= 33 && y >= a && y < b) G.wt[i] = -Math.max(0.001, Math.min((b - y) / 6 + 0.1 * wnoise(x * 0.2, y * 0.4), (x - 33) / 24, 2)); else if (x >= 30 && y >= a - 1 && m[i] === 4) G.wt[i] = clamp((y < a ? 0.7 : (y - b) / 3.4) + 0.12 + 0.2 * wnoise(x * 0.3, y * 0.4), 0.13, 9);
    if (x < 44 && m[i] === 4) { d = Math.abs(y - (46.4 + x * 0.115 + 0.9 * Math.sin(x * 0.16))); u = 0.3 + d / 4.6 + 0.14 * wnoise(x * 0.25, y * 0.5); G.wd[i] = u; }
    r = Math.sqrt((x - 103) * (x - 103) / 3.4 + (y - 48) * (y - 48) * 2.2); G.pp[i] = m1(r * 5.2 + 16 * wnoise(x * 0.09, y * 0.3), 64); G.pa[i] = 0.4 + 0.9 * Math.exp(-r / 6) + 0.3 * wnoise(x * 0.08, y * 0.3 + 9);
    /* turquoise at the rim, deep blue in the middle */
    d = Math.min(b - y, (x - 33) * 0.33); G.pb[i] = x > 92 && y < 50 ? 0.9 : d < 1.2 ? 3.7 : d < 2.6 ? 2.9 : d < 5 ? 2.1 : 1.1 + 0.5 * wnoise(x * 0.07, y * 0.2); 
  }
  /* depth for the fog, and where things settle */
  for (i = 0; i < NP; i++) { x = i % W; y = (i / W) | 0; h = m[i]; e = y > 0 && m[i - W] !== h && h ? 1 : 0; v = S[0][i]; r = wnoise(x * 0.35, y * 0.3); u = hsh(x * 7.7 + y * 3.1); a = m1(y * 0.9 + 2.2 * Math.sin(x * 0.1 + y * 0.1) + x * 0.12, 5);
    G.z[i] = [1, 0.95, 0.8, 0.62, clamp((58 - y) / 24, 0.1, 0.6), 0.45, 0.55, 0.2, 0.25][h];
    if (!h || h === 6) continue; d = h === 3 ? y - duneTop(x) : h === 2 ? y - midTop(x) : h === 1 ? y - farTop(x) : y - 43;
    /* thin snow: on the crests, then in long wind stripes, bare sand between */
    if (h < 4) G.sn[i] = (d < 1.6 ? 0.1 : 0.42 + d * 0.03 + (a < 2 ? 0 : 0.42)) + (wnoise(x * 0.12, y * 0.3) - 0.5) * 0.9 + (h === 3 && x < crestX(y) - 1 ? 0.14 : -0.16) + (h === 3 && Math.abs(x - crestX(y)) < 2 ? -0.5 : 0); else if (h === 4) G.sn[i] = 0.76 + (a < 1.6 ? 0 : 0.5) + (wnoise(x * 0.09, y * 0.24 + 40) - 0.5) * 1.1 + (y > 54 ? 0.2 : 0); else if (h === 5) G.sn[i] = e || S[0][i] === 5 && y > 8 && x > cliffL(y) + 2 ? 0.2 + r * 0.6 : 1.5; else if (h === 8) G.sn[i] = v === 5 ? 0.2 : 1.4;
    G.ha[i] = h === 4 ? (G.rip[i] === 3 ? 0.78 : 1.12) + (hsh((x >> 1) * 3.7 + y * 5.1) - 0.4) * 0.7 + (wnoise(x * 0.1, y * 0.24 + 7) - 0.5) * 1.3 : h === 3 || h === 2 ? (d < 1.5 && x & 2 ? 0.8 : a < 1.5 ? 1.05 : 1.5) + (hsh((x >> 1) * 1.7 + y * 3.1) - 0.5) * 0.8 : h === 8 && v === 5 || e && h === 5 ? 0.3 + u * 0.7 : 9;
    G.sl[i] = h === 4 ? 0.92 + (wnoise(x * 0.12, y * 0.42 + 5) - 0.5) * 1.7 : h === 3 || h === 2 ? 1.05 + (wnoise(x * 0.12, y * 0.36 + 2) - 0.5) * 1.5 + (d < 1.5 ? -0.5 : 0) : h === 8 && v === 5 || e && h === 5 ? 0.35 + r * 0.5 : 9;
    /* what the rain wakes: grass in drifts, flowers in drifts of one colour */
    if (h === 4 || h === 3 && y > 32 || h === 2 && y > 35) { b = wnoise(x * 0.085, y * 0.2 + 30) * 0.7 + wnoise(x * 0.3, y * 0.5 + 8) * 0.3; G.gr[i] = 0.22 + (b < 0.44 ? 0.3 : 1.1 - (0.6 - b) * 2) + (h === 4 ? 0 : (43 - y) * 0.09) + 0.14 * u; G.gm[i] = 7; G.gs[i] = b < 0.3 ? 3 : 2 + (u > 0.7 ? 2 : 0);
      a = wnoise(x * 0.1 + 50, y * 0.17 + 4); r = wnoise(x * 0.42 + 9, y * 0.8); if (h === 4 && a > 0.4 && r > 0.5 && !(y > 54 && x < 50 && r < 0.7)) { G.gm[i] = 18; G.gs[i] = [1, 3, 4, 0, 5][Math.floor(wnoise(x * 0.05 + 3, y * 0.09) * 4.9)]; if (u > 0.75) G.gs[i] = G.gs[i] === 1 ? 2 : G.gs[i]; G.gr[i] += 0.1; } }
    G.sn[i] = Math.max(0.03, G.sn[i]); G.ha[i] = Math.max(0.03, G.ha[i]); G.sl[i] = Math.max(0.03, G.sl[i]);
  }
  /* the green belt round the spring, always there: ragged grass, deeper at the palms */
  for (x = 31; x < 90; x++) { a = back(x); n = 1.2 + 2.6 * hsh((x >> 1) * 2.7) * (x > 48 && x < 80 ? 1 : 0.5); for (y = 0; y < n; y++) { i = Math.round(a - 1 - y) * W + x; if (m[i] === 4 || m[i] === 2 || m[i] === 3) { m[i] = 7; v = y > n - 1.2 ? 4 : y < 1 ? 1 : 2 + (hsh(x) > 0.5 ? 1 : 0); S[0][i] = v; S[1][i] = v; S[2][i] = v; G.sn[i] = y > n - 1.2 && x % 5 < 3 ? 0.4 : 1.5; G.ha[i] = G.sl[i] = G.gr[i] = 9; G.wt[i] = 9; } } }
  for (x = 36; x < 108; x++) { a = front(x); n = 0.4 + 1.8 * hsh((x >> 1) * 5.9) * (wnoise(x * 0.16, 3) > 0.45 ? 1 : 0.2); for (y = 0; y < n; y++) { i = Math.min(63, Math.ceil(a + y)) * W + x; if (m[i] === 4 && G.wt[i] > 0) { m[i] = 7; v = y < 1 ? 3 : 2; S[0][i] = v + 1; S[1][i] = v; S[2][i] = v; G.sn[i] = G.ha[i] = G.sl[i] = G.gr[i] = 9; } } }
}

/* ================= what the weather is just now ================= */
var P = {}, SK = [], CUR = [], HW = [1, 0, 0], PAL = [new Float32Array(NM * 3), new Float32Array(NM * 3), new Float32Array(NM * 3)], MIX = new Float32Array(NM * 3), HS = [0], HN = 9;
(function () { var i, j; for (i = 0; i < 3; i++) { SK.push([]); for (j = 0; j < HN; j++) SK[i].push(new Float64Array(3)); } for (j = 0; j < HN; j++) CUR.push(new Float64Array(3)); KEYS.forEach(function (q) { P[q] = 1e-9; }); })();
function ease_(w, n, dt, T) { var z, t, i; if (w[n] >= 1) return; t = Math.min(1, w[n] + dt / T); i = (1 - t) / (1 - w[n]); for (z = 0; z < w.length; z++) w[z] *= i; w[n] = t; }
function gust(s, x) { var p = m1(s.gt - x / 260, 1); return smooth01(p, 0, 0.25) * (1 - smooth01(p, 0.45, 0.9)); }
function wt(s, n) { return s.wt[WX.indexOf(n)]; }
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = { day: 0, dusk: 1, night: 2 }[o.tod] || 0, i, j, w, q, dt = k.dt, a, b, t, v, z;
  if (!s.wt) { s.wt = new Float64Array(12); s.wt[WX.indexOf(sc)] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.g = new Float64Array(8); s.g0 = 1; s.sc = sc; s.hr = n; s.ka = 99; s.gt = k.t / 6 % 1; s.ft = k.t * 20 % 128; s.wp = k.t * 5 % 64; s.mt = k.t * 5 % 1024; s.dd = k.t * 1.5 % 2048 + 1e-6; s.sw = k.t * 1.1 + 1e-6; s.wx = k.t * 9 % 256 + 1e-6; s.bow = -1; s.bi = 0; s.et = 3 + 1e-9; s.en = 0; EVK.forEach(function (e) { s[e] = 99.5; }); s.dt_ = 1.5 + 1e-9; s.dn = 0; }
  if (s.sc !== sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour') && s.ka > 6) { s.bow = 0; s.et = 5; s.en = 0; s.aft = 1; } else if (sc !== 'clear' && sc !== 'partly') s.bow = -1; s.sc = sc; s.ka = 0; }
  s.hr = n; s.ka += dt; ease_(s.wt, WX.indexOf(sc), dt, 10); ease_(s.hw, n, dt, 12); HW = s.hw;
  for (j = 0; j < KEYS.length; j++) { v = 0; q = KEYS[j]; for (w = 0; w < 12; w++) if (s.wt[w] > 0) v += (NUM[WX[w]][q] || 0) * s.wt[w]; P[q] = v; }
  for (j = 0; j < 8; j++) { q = SLOW[j]; t = j === 0 && s.bow >= 0 ? 1 : NUM[sc][q] || 0; v = s.g[j]; if (s.g0) v = t; else if (s.ka > (j > 5 ? 2 : 4)) v = v < t ? Math.min(t, v + dt / UP[j]) : Math.max(t, v - dt / DN[j]); s.g[j] = v; P[q] = v; } s.g0 = 0;
  s.gt += dt / 6; s.ft = m1(s.ft + dt * (26 + 6 * P.v), 128); s.wp = m1(s.wp + dt * (7 + 10 * P.bl + 3 * P.v), 64); s.mt += dt * 4; s.dd += dt * (1.3 + 6 * P.bl); s.sw += dt * (1 + 2.4 * P.bl); s.wx += dt * (5 + 30 * P.bl);
  HS = []; for (j = 0; j < HN; j++) CUR[j].fill(0);
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; HS.push(i); for (j = 0; j < HN; j++) { a = SK[i][j]; a.fill(0); for (w = 0; w < 12; w++) if (s.wt[w] > 0.001) { b = LT[WX[w]][i][j]; t = s.wt[w]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } for (z = 0; z < 3; z++) CUR[j][z] += a[z] * s.hw[i]; } }
  return sc;
}
/* one palette per hour: the material's own colours, wet when it rains, washed with the light of the weather */
function pals(fa, w12) {
  var hh, h, m, s, z, a, c, r, b, t, dk, li, air, am, lm, gy, cl = [235, 222, 255], wet = Math.min(1, P.wt * 1.05), g;
  for (hh = 0; hh < HS.length; hh++) { h = HS[hh]; dk = SK[h][3]; li = SK[h][4]; air = SK[h][5]; gy = SK[h][8][0];
    for (m = 1; m < MN; m++) { a = MT[m]; am = a.z * (0.12 + 0.5 * P.hz + (h ? 0.1 : 0)); g = m === 12 || m === 16 || m === 7 || m === 14 ? gy * 0.62 : m === 18 || m === 15 ? gy * 0.4 : gy;
      for (s = 0; s < 6; s++) { c = a.h[h][s]; r = (m * 6 + s) * 3; lm = (c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15) / 255; t = h === 0 ? (lm - 0.36) / 0.6 : h === 1 ? (lm - 0.18) / 0.65 : (lm - 0.12) / 0.7;
        for (z = 0; z < 3; z++) { b = c[z]; if (a.w && wet > 0.01) b += ((h === 0 ? a.w[s][z] : b * 0.82) - b) * wet; b += (dk[z] + (li[z] - dk[z]) * t - b) * g; if (P.su < 0.5 && h === 0 && m < 9) b += (dk[z] + (li[z] - dk[z]) * 0.62 - b) * 0.18 * (1 - P.su * 2); b += (air[z] - b) * am; if (fa > 0.01) b += (cl[z] - b) * fa * (s > 3 ? 0.5 : 0.12); PAL[h][r + z] = b < 0 ? 0 : b > 255 ? 255 : b; } } } }
  for (hh = 0; hh < HS.length; hh++) { h = HS[hh]; for (s = 0; s < 6; s++) { t = s / 5; for (z = 0; z < 3; z++) { b = 0; for (m = 0; m < 12; m++) if (w12[m] > 0.001) { c = WC[WX[m]][h]; b += (t < 0.5 ? c[0][z] + (c[1][z] - c[0][z]) * t * 2 : c[1][z] + (c[2][z] - c[1][z]) * (t * 2 - 1)) * w12[m]; } PAL[h][(72 + s) * 3 + z] = b + (cl[z] - b) * fa * 0.15; } } }
  /* colours that do not depend on the place: all hours mixed */
  for (r = 0; r < NM * 3; r++) { b = 0; for (hh = 0; hh < HS.length; hh++) b += PAL[HS[hh]][r] * HW[HS[hh]]; MIX[r] = b; }
}
function put(i, m, d) { var h, n, q, w, r = 1e-7, g = 1e-7, b = 1e-7, j = i * 3, k; for (n = 0; n < HS.length; n++) { h = HS[n]; w = HW[h]; k = (m * 6 + clamp(G.S[h][i] + d, 0, 5)) * 3; q = PAL[h]; r += q[k] * w; g += q[k + 1] * w; b += q[k + 2] * w; } fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; }
function pm(i, m, s) { var k = (m * 6 + s) * 3, j = i * 3; fb[j] = MIX[k]; fb[j + 1] = MIX[k + 1]; fb[j + 2] = MIX[k + 2]; }
function pq(x, y, m, s) { x = Math.floor(x); y = Math.floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; pm(y * W + x, m, s); }
function hue(m, s) { var k = (m * 6 + s) * 3; return [MIX[k], MIX[k + 1], MIX[k + 2]]; }

/* ================= sky ================= */
var FCL = [[[14, 19, 18], [11, 24, 21], [9, 27, 22], [5, 29, 23], [2, 33, 22], [0, 36, 0], [4, 31, -1]], [[6, 10, 9], [3, 15, 12], [1, 19, 11], [0, 22, 0], [4, 18, -1]], [[17, 24, 22], [8, 27, 24], [6, 31, 25], [1, 34, 24], [0, 40, 0], [6, 37, -1]]];
function heaven(k, s, F) {
  var x, y, i = 0, j, f, c = [0, 0, 0], a, z, w = s.hw, top = 36, c0 = CUR[6], c1 = CUR[7], q, X, ob = Math.floor(s.dd * 0.5), v;
  for (y = 0; y < top; y++) { f = Math.floor(y / top * 13) / 12 * 2; j = f < 1 ? 0 : 1; f = Math.min(1, f - j); for (z = 0; z < 3; z++) c[z] = CUR[j][z] + (CUR[j + 1][z] - CUR[j][z]) * f; for (x = 0; x < W; x++, i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  var open = clamp(1 - P.oc * 1.2 - P.ms - P.th - P.fg * 0.4, 0, 1), sa = w[2] * open; if (sa > 0.02) stars(k, s, sa);
  /* dusk: the sun has just gone behind the shoulder of the great dune, on the left */
  if (w[1] > 0.02) { a = w[1] * (0.25 + 0.75 * P.su) * (1 - P.oc * 0.8) * (1 - P.th * 0.8); puff(7, 33, 44, SK[1][2], 0.8 * a); puff(7, 31, 20, '#fff0b8', 0.75 * a); y = 29 + Math.round(9 * smooth01(w[2], 0, 0.5)) - Math.round(9 * smooth01(w[0], 0, 0.6)); if (P.su > 0.4 && P.oc < 0.6 && P.th < 0.5) disc(6, y, 4, '#fff4c0', smooth01(a, 0.1, 0.5)); }
  if (w[2] > 0.02 && P.su > 0.05) { a = smooth01(P.su, 0.25, 0.7) * w[2] * (1 - P.oc) * (1 - P.th); y = 8 + Math.round(22 * (1 - smooth01(w[2], 0, 0.85))); puff(83, y, 12, SK[2][4], 0.42 * a); for (i = -4; i < 5; i++) for (x = -4; x < 5; x++) if (x * x + i * i < 18 && (x + 2) * (x + 2) + (i + 1.4) * (i + 1.4) > 12) px(83 + x, y + i, '#fff8dc', a); i = 0; }
  if (P.oc > 0.02 && !W3.strip) for (y = 0, i = 0; y < 30; y++) for (x = 0; x < W; x++, i += 3) { v = G.st[(y + 8) * 256 + ((x - ob) & 255)]; a = clamp((v - 0.8 + P.oc * 0.52) * 5, 0, 1); if (a > 0) { f = clamp((G.st[(y + 9) * 256 + ((x - ob) & 255)] - 0.36) * 3 + y * 0.012, 0, 1); f = Math.floor(f * 4) / 4; a *= 0.8 * (1 - smooth01(y, 20, 30)); fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * a; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * a; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * a; } }
  if (W3.strip) return;
  a = wt(s, 'partly'); if (a > 0.01) for (j = 0; j < 3; j++) { q = FCL[j]; X = Math.round(m1(s.dd * 0.8 + [66, 128, 4][j], 190) - 45 - (1 - smooth01(a, 0, 1)) * 190); for (y = 0; y < q.length; y++) for (x = q[y][0]; x <= q[y][1]; x++) px(x + X, y + [5, 13, 2][j], q[y][2] < 0 ? mix(c0, CUR[1], 0.35) : x <= q[y][2] ? c1 : x <= q[y][2] + 6 && y < q.length - 2 ? mix(c0, c1, 0.6) : c0); }
  a = wt(s, 'windy'); if (a > 0.01) for (j = 0; j < 4; j++) { X = m1(s.dd * (0.9 + j * 0.13) + j * 53, 210) - 60; f = 36 - j * 4; for (x = 0; x < f; x++) { v = Math.sin(x / f * PI) * (1.3 + (j & 1)) * smooth01(a, 0, 1); for (y = 0; y < v; y++) px(X + x, 4 + j * 4.6 - x * 0.06 + y, y < 1 ? c1 : mix(c0, c1, 0.5), 0.7); } }
  if (s.sf.on) STORMF.draw(s.sf, fb, 128, 64, HW, [CUR[0], CUR[1], CUR[2]], null, null);
}
/* stars, the milky way as a slanting band of three calm tones, now and then a shooting star */
function stars(k, s, a) {
  var i, x, y, d, v, u; for (y = 0; y < 34; y++) for (x = 20; x < 84; x++) { d = (y - (33 - (x - 34) * 0.86)) / 7; d = Math.exp(-d * d); if (d < 0.14) continue; v = d * (0.55 + 0.9 * (G.nb[(y * 2 & 63) * 256 + (x * 2 & 255)] - 0.3)); v = Math.min(3, Math.floor(v * 5)); if (v > 0) bl3((y * W + x) * 3, [170, 176, 240], a * v * (x < 62 && y < 18 ? 0.08 : 0.14)); }
  for (i = 0; i < 70; i++) { x = Math.floor(hsh(i * 3.1) * 128); y = Math.floor(hsh(i * 7.7) * 30); px(x, y, i % 5 ? '#d8e4ff' : '#ffe8d0', a * (0.4 + 0.6 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.6 : 1)); }
  u = s.ss; if (u < 1.1) for (i = 0; i < 9; i++) { x = 58 + (u - i * 0.022) * 34; y = 5 + (u - i * 0.022) * 15; px(x, y, '#ffffff', a * (1 - i / 9) * Math.min(1, u * 5) * (1 - smooth01(u, 0.8, 1.1))); }
}

/* ================= land ================= */
function land(s) {
  var i, m, sn = P.sn * (0.93 + 0.07 * Math.sin(s.mt * 0.03)), sl = P.sl, ha = P.ha, gr = P.gr * 1.02, set = sn + sl + ha + gr > 0.02;
  for (i = 6 * W; i < NP; i++) { m = G.m[i]; if (!m || G.wt[i] <= P.fl && P.fl <= 0) continue; if (G.wt[i] < 0) { put(i, 4, (G.wt[i] - P.fl) * 6 > 0.7 ? -1 : -2); continue; }
    if (set) { if (G.sn[i] < sn) { put(i, 9, m === 5 ? 0 : 1); continue; } if (G.ha[i] < ha) { put(i, 11, 1); continue; } if (G.sl[i] < sl) { put(i, 10, 0); continue; } if (G.gr[i] < gr) { pm(i, G.gm[i], G.gs[i]); continue; } }
    put(i, m, 0); }
}
/* light nets, thrown up by the water on the ceiling and the back wall of the hollow */
function nets(k, s) {
  var n, i, x, y, a, b, t = s.mt * 0.55, e = (0.25 + 0.75 * P.su) * (1 - 0.7 * P.ms) * (1 - 0.6 * Math.max(0, P.fl)) * (1 - 0.5 * P.oc), d; if (e < 0.05) return; var c = HW[1] > 0.5 ? [255, 190, 110] : HW[2] > 0.5 ? [150, 210, 255] : [255, 246, 190], t1 = Math.floor(t), t2 = Math.floor(t * 0.7);
  for (n = 0; n < G.hol.length; n++) { i = G.hol[n]; x = i & 127; y = i >> 7; a = G.nb[((y * 2 + (t2 >> 1)) & 63) * 256 + ((x * 2 + t1) & 255)]; b = G.ds[((y * 2 + 17) & 63) * 256 + ((x * 2 - t1 + 60) & 255)]; d = Math.abs(a - b); if (d < 0.06) bl3(i * 3, c, e * (d < 0.03 ? 0.55 : 0.25)); }
}
/* a sheet of falling water. x centre, top, foot, half width, own number; what the wind does to it below yb */
function fall(s, x0, y0, y1, w, id, yb, mud) {
  var x, y, f, dx, c, v, b = P.bl * (0.55 + 0.45 * gust(s, x0)) + 0.03 * Math.sin(s.sw), i, q; if (w < 0.25) return;
  for (y = y0; y < y1; y++) { f = Math.max(0, y - yb) / (47 - yb); dx = b * 9 * Math.pow(f, 1.5) + 0.35 * Math.sin(y * 0.4 + id); q = w * (0.8 + 0.45 * f); for (x = Math.floor(x0 + dx - q); x < x0 + dx + q; x++) { v = G.tx[((Math.floor(7.5 * Math.sqrt((y - y0 + 1) * 6) - s.ft + id * 23)) & 127) * 64 + ((x + id * 11) & 63)]; c = Math.abs(x + 0.5 - x0 - dx) / q; if (v < 0.2 + 0.3 * c * f) continue; i = y * W + clamp(x, 0, 127); v = 2.2 + v * 3.2 - c * 0.7; pm(i, mud > 0.5 ? 17 : 16, clamp(v | 0, 1, 5)); } }
  /* foam where it strikes */
  if (y1 > 45) for (x = -3 - Math.round(w * 1.6); x <= 3 + w * 1.6; x++) { v = G.tx[((Math.floor(s.ft * 0.5) + id * 9) & 127) * 64 + ((x + 20) & 63)]; if (v > 0.35 + Math.abs(x) * 0.07 / (0.6 + w * 0.3)) { px(x0 + b * 9 + x, y1 - 1 - (v > 0.75 ? 1 : 0), hue(16, 5)); if (v > 0.6) px(x0 + b * 9 + x, y1, hue(16, 4)); } }
}
var XF = [[94.5, 8, 0.35, 1.7], [113, 7, 0.05, 1.9], [122.5, 7, 0.55, 1.8]];
function falls(s) {
  var n, q, w, su = s.sg < 12 ? smooth01(s.sg, 0, 1.4) * (1 - smooth01(s.sg, 5, 11)) : 0, xf = Math.max(P.xf, su * 0.8), mud = 0;
  for (n = 0; n < XF.length; n++) { q = XF[n]; if (xf <= q[2]) continue; w = clamp((xf - q[2]) * 2.6, 0, 1); fall(s, q[0], q[1], Math.round(q[1] + (47 - q[1]) * (P.xf < (NUM[s.sc].xf || 0) || s.sg < 2 ? smooth01(w, 0, 0.3) : 1)), q[3] * (w < 0.3 ? 0.2 + 1.6 * w : 0.455 + 0.75 * w), n + 1, n < 1 ? 40 : Math.min(40, holT(q[0]) + 1), mud); }
  /* the spring itself: out of a green crack in the lip, free through the air into the pool */
  fall(s, 105, 24, 48, 0.75 + 1.75 * P.v + su * 1.2, 0, 26, 0);
  for (n = 0; n < 15; n++) { w = 98 + n; q = Math.round(23.4 + 0.045 * (n - 7) * (n - 7) + 0.8 * hsh(n * 3.1)); pq(w, q, 7, n % 3 ? 4 : 3); if (n > 2 && n < 13) pq(w, q + 1, 7, 2); if (hsh(n * 1.7) > 0.3 && (n < 5 || n > 9)) { mud = 1.5 + 6 * hsh(n * 5.3) * (1 - Math.abs(n - 7) / 10); for (su = 0; su < mud; su++) pq(w + Math.round((Math.sin(s.sw + n) * 0.4 + P.bl * 2.4) * su / 6), q + 2 + su, 7, su > mud - 1.5 ? 4 : n & 1 ? 1 : 2); } }
}

/* ================= date palms ================= */
/* base x y, crown x y, bow of the trunk, trunk width, frond length, crown seed */
var PL = [[52, 46, 45, 28, -2, 2, 9.6, 5], [69, 46, 80, 29, 4, 2, 9.5, 9], [60, 47, 67, 17, -2.5, 3, 13, 1]];
var FA = [-2.7, -0.35, -1.9, -1.2, -3.05, 0.05, -2.3, -0.8, -1.57, -2.95, -0.1, -2.05, -1.0];
function palm(k, s, q, n) {
  var i, u, x, y, a, g = gust(s, q[2]), lean = P.bl * (0.5 + 0.9 * g) + (s.lean < 7 ? smooth01(s.lean, 0, 1.4) * (1 - smooth01(s.lean, 2.6, 6)) * 0.7 : 0), hh = q[1] - q[3], cx = q[2] + lean * hh * 0.19 + Math.sin(s.sw * 0.8 + n) * 0.4, cy = q[3] + lean * lean * hh * 0.03, sn = P.sn > 0.45 || P.ha > 0.5 || P.sl > 0.6 ? 1 : 0, side = HW[2] > 0.5 ? 1 : 0, w = q[5];
  for (y = Math.round(cy); y <= q[1]; y++) { u = (q[1] - y) / (q[1] - cy); x = q[0] + (cx - q[0]) * Math.pow(u, 1.35) + q[4] * Math.sin(u * PI) * 0.6; a = Math.round(x - w / 2); i = m1(y + n, 3); for (var j = 0; j < w; j++) pq(a + j, y, 13, clamp((side ? j : w - 1 - j) * (w > 2 ? 1.5 : 2.4) + (i === 0 ? 0 : 1.6), 0, 5) | 0); if (u < 0.1 && w > 2) { pq(a - 1, y, 13, 1); } }
  /* back fronds dark, front fronds light; each droops by its own weight and turns with the wind */
  for (i = 0; i < 13; i++) { frond(s, cx, cy, FA[i] + (hsh(q[7] + i * 3.1) - 0.5) * 0.3, q[6] * (0.86 + 0.28 * hsh(q[7] * 3 + i)), i < 4 ? 0 : i < 9 ? 1 : 2, lean, i + n * 4, i > 3 ? sn : 0); if (i === 8 && n !== 1) bunch(s, cx, cy, n); }
}
function bunch(s, cx, cy, n) { var i, x, y, d = Math.sin(s.sw * 0.9 + n) * 0.5 + P.bl * 1.6; for (i = 0; i < 2; i++) { x = cx + (i ? 2.6 : -2.6); for (y = 1; y < 5 + (n ? 1 : 0); y++) { pq(x + d * y / 5, cy + y, 15, y < 2 ? 1 : 3); if (y > 1 && y < 5) pq(x + (i ? 1 : -1) + d * y / 5, cy + y, 15, y & 1 ? 4 : 1); } } }
function frond(s, x, y, a, len, tn, lean, ph, sn) {
  var n, u, sw = 0.09 * Math.sin(s.sw * 1.25 + ph * 1.7) + P.bl * 0.09 * Math.sin(s.sw * 4.1 + ph * 2.3), l, X, Y, i, c = tn + 1; a += sw + Math.min(1.3, lean) * 0.3 * Math.max(-0.4 - a, -0.2);
  var gq = 1.5 / len;
  for (n = 0; n < len; n++) { u = n / len; a += gq * Math.cos(a) * (0.55 + u) * (1 - 0.45 * Math.min(1, lean)) - lean * 0.12 * Math.sin(a) + sw * 0.03; x += Math.cos(a); y += Math.sin(a) * 0.86; X = Math.floor(x); Y = Math.floor(y);
    l = n < 2 ? 0 : (n & 1 ? 2.4 : 1.5) * (1 - u * u * 0.75); for (i = 1; i <= l; i++) pq(X + (lean > 0.6 ? i - 1 : 0), Y + i, 14, i > 1 ? Math.max(0, tn - 1) : tn); pq(X, Y, 14, u > 0.72 ? c + 2 : c + 1); if (tn && u < 0.6 && n > 1 && n & 1) pq(X, Y - 1, 14, c + 1); if (sn && u > 0.15 && u < 0.9 && (P.sn > 0.45 || n % 3)) pq(X, Y - 1, P.sn > 0.45 ? 9 : P.ha > 0.5 ? 11 : 10, 5); }
}

/* ================= the pool ================= */
var RW = new Float32Array(64); (function () { for (var i = 0; i < 64; i++) RW[i] = Math.pow(0.5 + 0.5 * Math.sin(i / 64 * TAU), 1.8) * 2 - 0.75; })();
var BG = new Float32Array(46 * W * 3), RS = [[0, 1, 11], [-5, 9, 14], [-2, 10, 16], [3, 9, 16], [6, 9, 14], [-8, 10, 13], [0, 12, 17]];
function MIXc(i) { return [MIX[i * 3], MIX[i * 3 + 1], MIX[i * 3 + 2]]; }
/* what the pool sees, taken before the palms are drawn and smoothed into broad patches */
function mirror() {
  var x, y, z, j, a, b, S = W * 3, v; for (y = 0; y < 46; y++) for (z = 0; z < 3; z++) { a = y * S + z; v = fb[a] * 5; for (x = 1; x < 5; x++) v += fb[a + x * 3]; for (x = 0; x < W; x++) { BG[a + x * 3] = v / 9; v += fb[a + (x + 5 > 127 ? 127 : x + 5) * 3] - fb[a + (x < 4 ? 0 : x - 4) * 3]; } }
  for (y = 0; y < 44; y++) for (j = y * S, b = j + S; j < b; j++) BG[j] = (BG[j] + BG[j + S] + BG[j + S + S]) / 3;
  /* at dusk the mirror is rose and violet: orange over blue would only be mud */
  if (HW[1] > 0.02) for (j = 0; j < 44 * S; j += 3) { v = BG[j]; BG[j] = v * (1 - (0.18 + 0.34 * P.th) * HW[1]); BG[j + 1] *= 1 - 0.36 * HW[1]; BG[j + 2] += (v * 0.42 - BG[j + 2] * 0.25) * HW[1]; }
}
function pool(s) {
  var x, y, i, j, w, am, dx, sy, fl = P.fl, wp = s.wp, rf, d, c, k, q, r, wx = Math.floor(s.wx * 0.55), sk = P.sk, sf = P.sf, hf = P.hf, gl = P.gl * P.su, wc = P.wc, ic = P.ic, flo = sk + sf + hf + ic > 0.02, drift = Math.floor(s.mt * 0.25), wv = Math.floor(s.wx * 1.5), mud = smooth01(P.fl, 0.4, 0.9), f, cp = P.cp, dark = 1 - 0.18 * P.ms, yl, hb = 0.9 + 0.1 * (1 - HW[0]) - 0.12 * HW[1] + 0.1 * HW[2], n, a0, nt = (1 - P.oc) * (1 - P.fg) * (1 - P.sk), tr = 1 - 0.48 * HW[0] * nt - 0.2 * HW[2], tg = 1 - 0.04 * HW[0] * nt;
  for (y = 44; y < H; y++) for (x = 28; x < W; x++) { i = y * W + x; if (G.wt[i] > fl) continue; yl = G.yl[x];
    /* rings from the foot of the fall, and long waves before the wind */
    w = RW[(G.pp[i] - wp) & 63]; q = (G.st[((y * 3) & 63) * 256 + ((x * 2 - wx) & 255)] - 0.5) * 5 * cp; am = G.pa[i] * (0.35 + 0.4 * cp); dx = Math.round(w * am * 1.5 + q * 0.9); d = Math.max(0, y - yl); sy = Math.floor(yl - 1.5 - d * 2.7 + w * am); if (sy < 0) sy = 0; if (sy > 44) sy = 44; j = (sy * W + clamp(x + dx, 0, 127)) * 3;
    c = G.pb[i] + w * am * 0.75 + q * 0.8; 
    /* wind: short steep wavelets run to the right, their heads white */
    if (wc > 0.02) { f = G.nb[((y * 3) & 63) * 256 + ((x - (wv >> 1)) & 255)]; q = RW[(x * 4 + y * 17 - wv * 2 + Math.floor(f * 190)) & 63]; c += q * 0.9 * wc; if (q > 0.9 && G.ds[((y * 3 + 20) & 63) * 256 + ((x - (wv >> 1)) & 255)] > 0.53) c += 3.2 * wc; }
    if (gl > 0.02 && w > 0.9 && G.ds[((y * 7) & 63) * 256 + ((x * 2 + drift) & 255)] > 0.6) c += 2.6 * gl; c = c < 0 ? 0 : c > 5 ? 5 : c | 0; k = (72 + c) * 3; f = G.wt[i - W] > fl ? 1 : y < 63 && G.wt[i + W] > fl && x < 104 ? 2 : 0; if (f) k = (f === 1 ? 72 : 76) * 3; rf = P.rf * hb * (c > 3 ? 0.45 : 1) * (0.72 + 0.5 * Math.min(1, d / 9)); rf = rf > 0.92 ? 0.92 : f ? rf * 0.35 : rf; r = i * 3;
    if (flo) { q = Math.min((P.fl - G.wt[i]) * 2.2, d * 0.35 + 0.4); f = G.nb[((y * 2 + 11) & 63) * 256 + ((x - drift) & 255)] - q * 0.1;
      if (sf > 0.02 && f > 0.9 - 0.5 * sf) { pm(i, 10, f > 0.95 - 0.5 * sf ? (f > 1.04 - 0.5 * sf ? 4 : 3) : 1); continue; }
      if (ic > 0.02 && (f - q * 0.16 > 0.92 - 0.6 * ic)) { pm(i, 9, f - q * 0.16 > 0.97 - 0.6 * ic ? 2 : 4); continue; }
      if (hf > 0.02 && hsh((x >> 1) * 1.9 + y * 7.3) < hf * 0.5 * (f - 0.28)) { pm(i, 11, x & 1 ? 5 : 4); continue; }
      if (sk > 0.02 && G.ds[((y * 11) & 63) * 256 + (((x >> 1) - (wv >> 2)) & 255)] > 0.94 - 0.36 * sk) { q = 27 * 3; fb[r] = MIX[q]; fb[r + 1] = MIX[q + 1] * 0.96; fb[r + 2] = MIX[q + 2] * 0.94; continue; } }
    if (mud > 0) { f = G.nb[((y * 3) & 63) * 256 + ((x * 2 - wx * 2) & 255)]; f = clamp((mud * 1.5 - 0.6 * smooth01(x, 86, 108) - f), 0, 1) * mud; q = (102 + (c < 1 ? 1 : c > 4 ? 5 : c + 1)) * 3; fb[r] = ((MIX[k] + (MIX[q] - MIX[k]) * f) * (1 - rf) + BG[j] * rf) * dark; fb[r + 1] = ((MIX[k + 1] + (MIX[q + 1] - MIX[k + 1]) * f) * (1 - rf) + BG[j + 1] * rf) * dark; fb[r + 2] = ((MIX[k + 2] + (MIX[q + 2] - MIX[k + 2]) * f) * (1 - rf) + BG[j + 2] * rf) * dark; continue; }
    fb[r] = (MIX[k] * (1 - rf) + BG[j] * rf * tr) * dark; fb[r + 1] = (MIX[k + 1] * (1 - rf) + BG[j + 1] * rf * tg) * dark; fb[r + 2] = (MIX[k + 2] * (1 - rf) + BG[j + 2] * rf) * dark; }
  /* each palm hangs in the water as a few broken upright strokes, trunk above, crown below */
  a0 = clamp(P.rf * 1.5, 0, 0.8) * (1 - P.fg * 0.7) * (1 - mud) * (1 - 0.8 * Math.min(1, sf + ic)); if (a0 > 0.04) { q = mix(MIXc(72), hue(14, 0), 0.35 + 0.3 * HW[0]); for (n = 0; n < 3; n++) for (j = 0; j < 7; j++) { r = PL[n]; f = RS[j]; for (y = Math.round(r[1] + f[1] * (r[1] - r[3]) / 37); y <= r[1] + f[2] * (r[1] - r[3]) / 37; y++) { d = Math.sin(y * 0.95 + j * 1.7 - s.wp * TAU / 64); if (d < -0.8 + 0.4 * cp + 0.4 * wc) continue; x = Math.round(r[0] + (r[2] - r[0]) * (j ? 1 : clamp((y - r[1]) / 14, 0, 1)) + f[0] + Math.sin(y * 0.45 + n - s.wp * TAU / 64) * (0.35 + 0.9 * cp)); if (y > 45 && y < H && G.wt[y * W + x] <= fl) { px(x, y, q, a0); if (!j) px(x + 1, y, q, a0 * 0.8); } } } }
  /* the moon's path: short bars that open and close */
  if (HW[2] > 0.05 && P.su > 0.3 && P.oc < 0.6) { d = HW[2] * P.su * (1 - P.th) * (1 - P.fg * 0.7); for (y = 50; y < 61; y++) { w = 1 + 1.9 * (0.5 + 0.5 * Math.sin(s.wp * TAU / 64 * 2 + y * 1.9)) + (y > 57 ? 1 : 0); for (x = Math.floor(85 - w + Math.sin(y * 2.3 + s.sw * 0.7)); x < 85 + w; x++) if (G.wt[y * W + x] <= fl) px(x, y, '#f4f4e4', d * (y > 55 ? 0.9 : 0.6) * (0.2 + 0.8 * smooth01(Math.sin(y * 2.7 + s.wp * TAU / 64 + 0.6 * Math.sin(y * 5.1)), -0.5, 0.3))); } }
}
/* the wadi comes down from the left: brown, quick, full of long streaks */
function wadi(s) {
  var x, y, i, v, f = (P.fl - 0.4) / 0.6 * 1.18; if (f <= 0.02) return; var t = Math.floor(s.ft * 0.5 + s.mt * 6), rd = smooth01(f, 0, 0.5) * 60;
  for (y = 43; y < 56; y++) for (x = 0; x < 44 && x < rd; x++) { i = y * W + x; if (G.wd[i] > f || G.wt[i] <= 0 && x > 38) continue; v = G.tx[((t - x * 3) & 127) * 64 + ((y * 5 + (x >> 4)) & 63)]; pm(i, 17, clamp((1.2 + v * 3.6 + (G.wd[i] > f - 0.14 ? 1 : 0)) | 0, 0, 5)); }
}
/* rings where something fell in: x, y, age */
function ringw(x, y, u, c, R) { var r = 3.6 + u * (R || 9), i, X, a, b, la = -9, lb = -9; if (u < 0 || u > 1) return; for (i = 0; i < 36; i++) { X = i / 36 * TAU; a = Math.round(x + Math.cos(X) * r); b = Math.round(y + Math.sin(X) * r * 0.36); if (a === la && b === lb) continue; la = a; lb = b; if (r < 7 && a !== Math.round(x - r) && a !== Math.round(x + r) ? Math.abs(a - x) > r - 1.6 : b !== Math.round(y) && r < 7 && Math.abs(a - x) > r - 1) continue; if (a >= 0 && a < W && b > 44 && b < H && G.wt[b * W + a] <= P.fl) px(a, b, c, (1 - u) * 0.7); } }
function splash(x, y, u, h, c) { var i, a, b; if (u < 0 || u > 1) return; for (i = -3; i <= 3; i++) { a = h * (1 - Math.abs(i) / 4.4) * (0.6 + 0.6 * hsh(i * 3.3 + x)) * Math.sin(u * PI); for (b = 0; b < a; b++) px(x + i * (0.8 + u * 0.7), y - b, c, b > a - 1.5 ? 0.7 : 1); } }

/* ================= sand on the move ================= */
/* smoke off the crests: thick at the crest, torn and thin further out */
function smoke(k, s) {
  var x, y, a, h, n, d, e = P.sm, t = Math.floor(s.wx * 1.4), c = mix(hue(3, 5), CUR[2], HW[0] * 0.25), q, u, j, R; if (e < 0.03) return;
  for (q = 0; q < 2; q++) for (x = q ? 60 : 4; x < (q ? 98 : 76); x++) { u = q ? x - 80 : x - 27; R = u < 0 ? 1 + u / (q ? 20 : 24) : 1 - u / (q ? 18 : 50); if (R <= 0) continue; d = q ? midTop(x) : duneTop(x); if (u > 0) d = d * (1 - 0.5 * e) + (q ? 28.5 : 20) * 0.5 * e; h = (2.5 + 8 * e) * (0.55 + 0.6 * G.ds[((x - t) & 255) + 256 * 20]) * (q ? 0.6 : 1);
    for (y = 0; y < h; y++) { j = Math.floor(d - y); if (j < 0) break; n = G.ds[(((j * 3) & 63) * 256) + ((x * 2 - t * 2 + y * 2) & 255)]; a = (n - 0.34) * 2.6 * (1 - y / h) * Math.min(1, R * 1.6) * (0.45 + 0.75 * e); if (a > 0.08) bl3((j * W + x) * 3, c, Math.min(4, Math.ceil(a * 5)) * 0.2); } }
}
/* ribbons of sand snaking low over the floor */
function ribbons(s) {
  var x, y, v, a, e = clamp((P.bl - 0.25) * 1.4, 0, 1) * (1 - P.wt), t = Math.floor(s.wx * 1.8), c = hue(4, 5), i, yy; if (e < 0.02) return;
  for (y = 36; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; if (G.m[i] !== 4 && G.m[i] !== 3 && G.m[i] !== 2) { if (y < 58 && G.m[i] !== 7) continue; } if (G.wt[i] <= P.fl) continue; yy = y * 4 + Math.floor(3 * Math.sin((x - t * 0.5) * 0.09)); v = G.ds[(yy & 63) * 256 + ((x - t) & 255)]; a = (v - 0.56) * 9 * e; if (a > 0.1) bl3(i * 3, c, Math.min(1, Math.ceil(a * 3) / 3) * 0.62); }
}
/* a slab of sand lets go under the crest, slides down the slip face and leaves a new shadow line; the wind slowly fills it again */
function slab(s) {
  var u = s.sb, x, y, f, a, b, w, e, i, v; if (u > 60) return; e = 1 - smooth01(u, 36, 58);
  f = clamp(u / 4.5, 0, 1); f = f * f * (3 - 2 * f);
  for (y = 24; y < 43; y++) { a = crestX(y); b = (y - 24) / 19; w = 4 + 7 * b; for (x = Math.ceil(a + 1); x < a + 4 + w + 6 * b; x++) { i = y * W + x; if (G.m[i] !== 3) continue; v = x - a - 1.5 - 5 * b; if (Math.abs(v - w * 0.45) > w * 0.55 + Math.sin(y * 1.3) * 0.8) continue;
      if (b < f * 1.05) { if (b > f - 0.3 && u < 5.2) { put(i, 3, G.nb[((y * 3 - Math.floor(u * 22)) & 63) * 256 + x * 3] > 0.5 ? 2 : 1); } else if (b < 0.16 && hsh(x) < e * 1.2) put(i, 3, -1); else if (v < 1 && e > 0.2) put(i, 3, -1); else if (v > w * 0.9 && e > 0.1 || b > 0.84 && f > 0.9 && e > hsh(x * 3)) put(i, 3, 1); else if (e > 0.5) put(i, 3, 1); } } }
  if (u > 2 && u < 7) for (i = 0; i < 26; i++) { v = (u - 2) / 5; x = 44 + 15 * hsh(i * 3.1) + v * 6; y = 41 - 6 * v * hsh(i * 5.7) - 2 * hsh(i * 1.7); px(x, y, hue(3, 4), 0.6 * (1 - v)); px(x + 1, y, hue(3, 5), 0.4 * (1 - v)); }
}
/* a dust devil wanders over the plain on the left: a thin leaning whirl with a torn foot */
function devil(k, s) {
  var u = s.dv, x, y, h, f, w, c0, c1, X, j, a, v; if (u > 17) return; a = smooth01(u, 0, 2.5) * (1 - smooth01(u, 14, 17)); c0 = hue(4, 5); c1 = mix(hue(4, 5), hue(3, 2), 0.6); X = 2 + u * 1.9 + 2 * Math.sin(u * 0.9); h = 22 * a;
  for (y = 0; y < h; y++) { f = y / 22; w = y < 3 ? (5.5 - y * 1.5) * a : 1.3 + 4.4 * Math.pow(f, 1.25); v = X + 4 * f * f + 1.3 * Math.sin(y * 0.33 - u * 2.1) * f; for (j = -w; j <= w; j++) { x = G.nb[((y * 5 - Math.floor(u * 26)) & 63) * 256 + ((Math.floor(j * 6 + u * 40)) & 255)]; if (x < 0.3 + 0.17 * f * f + (y < 3 ? 0.12 : 0)) continue; if (v + j > 91) continue; px(v + j, 47.5 - y, j < -w * 0.1 ? c0 : c1, (0.8 - 0.42 * f) * a); } }
}
/* the wall of sand: a towering front that leans over the dunes and boils up its own face */
var WB = new Float64Array(256);
function wall(k, s) {
  var x, y, a, X = -74 + smooth01(P.ms, 0, 1) * 118 + 9 * Math.sin(k.t * 0.15 + 0.6), t = Math.floor(s.wx * 0.5), up = s.wx * 0.1, t2 = Math.floor(s.wx * 0.25), d, n, i, c = [], j, L, b = WB, e; if (P.ms < 0.01) return;
  for (j = 0; j < 6; j++) c.push(mix(CUR[6], CUR[7], j / 5));
  for (y = 0; y < 62; y++) { e = 17 * Math.sin((1 - y / 60) * 2.2) - 12 + (y > 40 ? 9 * smooth01(y, 40, 56) : 0); n = y * 0.075 + up * 0.7; b[y] = X + e + wnoise(n, 3) * 17 - 8 + Math.pow(wnoise(n * 2.6, 9), 1.4) * 9 + (wnoise(n * 7, 5) - 0.5) * 4; }
  for (y = 0; y < 60; y++) for (x = 0; x < b[y] && x < W; x++) { d = b[y] - x; i = (y * W + x) * 3; n = G.bw[((y + Math.floor(up * 9)) & 63) * 256 + ((x + 30 - t2) & 255)] - (y - 24) * 0.022 + (d < 5 ? 1.1 : d < 14 ? 0.4 : -0.1); j = n > 1.7 ? 5 : n > 0.75 ? 4 : n > -0.25 ? 3 : n > -1.15 ? 2 : 1; if (d < 1.4 && y < 48) j = 5; a = y > 47 ? 0.88 - (y - 47) * 0.07 : 0.88; bl3(i, c[j], a); }
  /* thinner sheets of sand run ahead of it over everything */
  for (y = 0; y < H; y++) for (x = 28; x < W; x++) { n = G.ds[((y * 3 + (x >> 3)) & 63) * 256 + ((x - t * 5) & 255)]; a = (n - 0.42) * 3 * P.ms * smooth01(x, 26, 64); if (a > 0.12) bl3((y * W + x) * 3, c[3], Math.min(3, Math.ceil(a * 3)) * 0.13); }
}

/* ================= light, mist, rainbow ================= */
/* shadows of clouds slide over the dunes, up the cliff and across the pool */
function shadows(k) {
  var x, y, a, b, j, m; if (P.sh < 0.02) return;
  for (y = 19; y < H; y++) { b = y * 0.9 + 3 * Math.sin(y * 0.2) - k.t * 7; for (x = 0; x < W; x++) { m = G.m[y * W + x]; if (!m) continue; a = clamp((G.nb[((y * 0.9 + 14) & 63) * 256 + (((x + b) * 0.42) & 255)] - 0.47) * 9, 0, 1); a = Math.ceil(a * 3) / 3; if (a > 0) { a *= 0.3 * P.sh; j = (y * W + x) * 3; BG[j] *= 1 - a; BG[j + 1] *= 1 - a * 1.2; BG[j + 2] *= 1 - a * 0.25; } } }
}
/* fog lies in the hollow like a second lake: crests, crowns and the cliff stand out of it */
function fogs(k, s) {
  var x, y, i, z, a, n, f = P.fg, c = CUR[5], d1 = Math.floor(s.mt * 0.55), d2 = Math.floor(s.mt * 0.3), lv, op, cc, hi = mix(CUR[5], CUR[4], 0.5);
  for (y = 18; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; z = G.wt[i] <= P.fl ? 0.42 : G.z[i]; lv = 33.5 + 2.4 * Math.sin(x * 0.07 + s.mt * 0.035) + 1.6 * Math.sin(x * 0.19 - s.mt * 0.05) + (x > 90 ? 6 : 0); n = G.nb[((y * 2 + 5) & 63) * 256 + ((x + d1) & 255)] - 0.47; op = smooth01(y, lv - 3, lv + 6); if (y > 50) op *= 1 - (y - 50) * 0.045; a = op * (0.35 + 0.75 * z) + n * 1.5 * op + (z > 0.7 ? 0.22 : 0); a = Math.ceil(clamp(a, 0, 1) * 7) / 7 * f; if (a <= 0) continue; cc = y < lv + 1 && n > -0.05 ? hi : c; bl3(i * 3, cc, a * 0.92); }
  /* two banks closer to us let the palms come and go */
  for (y = 40; y < 56; y++) for (x = 0; x < W; x++) { n = G.st[((y * 2 + 9) & 63) * 256 + ((x - d2 * 2) & 255)]; a = clamp((n - 0.5) * 4, 0, 1) * (1 - Math.abs(y - 47) / 9) * f; if (a > 0.1) bl3((y * W + x) * 3, hi, Math.ceil(a * 3) * 0.2); }
}
/* the spring is warm: in the cold it steams */
function steam_(k, s) { var x, y, n, a, t = Math.floor(s.mt * 0.8), c = mix(CUR[4], '#ffffff', 0.4); if (P.ps < 0.03) return; for (y = 34; y < 56; y++) for (x = 40; x < 112; x++) { n = G.nb[((y * 2 + t * 2) & 63) * 256 + ((x + (y >> 1) - (t >> 2)) & 255)]; a = clamp((n - 0.42) * 3.4, 0, 1) * smooth01(y, 34, 46) * (1 - smooth01(y, 49, 56)) * smooth01(x, 40, 56) * (1 - smooth01(x, 98, 112)); if (a > 0.1) bl3((y * W + x) * 3, c, Math.ceil(a * 4) * 0.13 * P.ps); } }
function bow(s, a) {
  var x, y, d, i, cl = [[255, 110, 110], [255, 186, 90], [255, 240, 120], [124, 228, 140], [110, 194, 255], [168, 140, 244]]; if (a < 0.01) return;
  for (y = 5; y < 45; y++) for (x = 62; x < W; x++) { d = 46 - Math.sqrt((x - 116) * (x - 116) + (y - 52) * (y - 52)); if (d < 0 || d >= 5.5) continue; i = Math.floor(d / 5.5 * 6); bl3((y * W + x) * 3, cl[i], a * (G.m[y * W + x] === 5 || G.m[y * W + x] === 6 ? 0.32 : 0.6) * smooth01(y, 4, 14)); }
}

/* ================= the bank in front ================= */
/* reeds and rushes on the near shore, right */
function reeds(s) {
  var i, j, x, y, h, l = P.bl * (0.5 + 0.6 * gust(s, 112)), sn = P.sn > 0.45 || P.sl > 0.5 || P.ha > 0.5, b; for (i = 0; i < 10; i++) { x = 109 + i * 1.7 + hsh(i) * 2; h = 5 + 6.5 * hsh(i * 2.3) * Math.sin((i + 3) / 13 * PI); b = (hsh(i * 7.1) - 0.5) * 0.6 + l * 1.1 + 0.1 * Math.sin(s.sw * 1.1 + i * 0.6); for (j = 0; j < h; j++) { y = 63.5 - j; pq(x + b * j * j / h * 0.75, y, 7, j > h - 2 ? 5 : j < 2 ? 1 : i % 3 + 1); } if (sn && i & 1) pq(x + b * h * 0.75, 63 - h, 9, 5); else if (i % 4 === 1) { pq(x + b * h * 0.75, 63 - h, 13, 3); pq(x + b * h * 0.75, 62 - h, 13, 4); } }
}

/* ================= what happens now and then ================= */
var EVK = ['sb', 'dv', 'sg', 'rk', 'lean', 'ss', 'fr'], EV = { clear: ['sb', 'dv', 'fr', 'rk'], partly: ['dv', 'sb', 'fr', 'rk'], windy: ['lean', 'sb', 'lean', 'fr'], cloudy: ['rk', 'sb', 'fr'], fog: ['fr', 'rk'], rain: ['sg', 'fr', 'rk'], downpour: ['rk', 'fr', 'lean'], hail: ['fr', 'rk'], sleet: ['rk', 'fr', 'lean'], snow: ['sb', 'fr', 'rk'], lightning: ['rk', 'sb', 'fr'], storm: ['f0cc98 fbe2b0 fff2cc a45868 ffe0a4 f4c48c b45c64 f0a874 .42', 'a03c4c f0744c ffc870 501c4c f89458 c8604c 4c1c48 d06850 .42', '24305c 485c8c 90a4b8 1c2448 b8c4d0 687898 2c2848 7c7088 .45'] };
function events(k, s) {
  var i, q, L = EV[s.sc], dt = k.dt; for (i = 0; i < 7; i++) if (s[EVK[i]] < 90) s[EVK[i]] += dt; s.et -= dt;
  if (s.et <= 0) { q = L[s.en % L.length]; if (s.aft) { q = 'sg'; s.aft = 0; } s.en++; if (HW[2] > 0.5 && s.en % 2 && P.oc < 0.5) s.ss = 0; if (s[q] > (q === 'sb' ? 60 : q === 'dv' ? 17 : 14)) s[q] = 0; s.et = 9 + 3 * hsh(s.en * 3.7); }
  s.dt_ += dt; if (s.dt_ > 5) { s.dt_ -= 5; s.dn++; }
}
/* ripe dates drop into the pool, one, two or three; an old frond comes down and drifts off with the wind */
function dates(k, s) {
  var i, t, x, y, u, q, c = hue(15, 3), w = hue(12, 5), n = 1 + s.dn % 3; for (i = 0; i < n; i++) { q = PL[(s.dn + i) % 3 === 0 ? 2 : (s.dn + i) % 3 === 1 ? 2 : 0]; t = s.dt_ - 0.2 - i * 0.55; x = q[2] + [4, 13, -2][(s.dn + i) % 3] + P.bl * 6; y = q[3] + 5; u = Math.sqrt((51 + i * 2 - y) / 55); if (t < 0) continue; if (t < u) { y += 55 * t * t; px(x, y, c); px(x, y - 1, hue(15, 4)); } else { t -= u; q = 51 + i * 2; if (G.wt[q * W + clamp(Math.round(x), 0, 127)] > P.fl) { if (t < 6) px(x, q, c, Math.min(1, 6 - t)); continue; } if (t < 0.36) { u = Math.sin(t / 0.36 * PI) * 4; for (y = 0; y < u; y++) px(x, q - y, w); px(x - 1 - t * 5, q - u * 0.6, w); px(x + 1 + t * 5, q - u * 0.6, w); } ringw(x, 51 + i * 2, (t - 0.25) / 2.6, w, 12); } }
  t = s.fr; if (t < 13) { u = clamp(t / 1.7, 0, 1); if (t < 1.7) { x = 72 + 5 * Math.sin(t * 3) + P.bl * 7 * u; y = 21 + 31 * u * u; } else { x = 72 + 5 * Math.sin(5.1) + P.bl * 7 + (t - 1.7) * (2.2 + P.bl * 2); y = 52 + 5 * smooth01(t, 2, 9); if (t < 4) ringw(x, y, (t - 1.7) / 2.3, w, 13); } n = 9 * (1 - smooth01(t, 11, 13)); for (i = 0; i < n; i++) { q = Math.round(y - (t < 1.7 ? Math.sin(t * 5) * (i - 4) * 0.6 : i > 6 ? 1 : 0)); if (t >= 1.7 && G.wt[clamp(q, 0, 63) * W + clamp(Math.round(x + i - 4), 0, 127)] > P.fl) continue; pq(x + i - 4, q, 14, i > 6 ? 4 : 3); if (i & 1 && i < 8) pq(x + i - 4, q + 1, 14, 1); } }
}
/* three blocks break from the lip and drop into the water */
function rocks(k, s) { var u = s.rk, n, t, x, y, T, w = hue(16, 5); if (u > 5) return; for (n = 0; n < 3; n++) { t = u - n * 0.35; if (t < 0) continue; x = 95.5 + n * 1.8 - 3 * Math.min(t, 1); T = 1.05; if (t < T) { y = 16 + 32 * t * t; pq(x, y, 8, 4); pq(x + 1, y, 8, 3); pq(x, y + 1, 8, 1); if (n < 2) pq(x + 1, y + 1, 8, 1); } else { x = 95.5 + n * 1.8 - 3; splash(x, 51, (t - T) / 0.8, 7 + 2 * (n & 1), w); ringw(x, 52, (t - T) / 2.4, w, 15); } } }

/* ================= what falls from the sky ================= */
function kind(r, rn, hl, st, fk) { return r < rn * 0.95 ? 0 : r < hl * 0.27 ? 1 : r < st * 0.45 ? 2 : r < fk * 0.4 ? 3 : -1; }
function sky_(k, s) {
  if (W3.strip) return; var R = s.rn, i, q, a, dt = k.dt, x, y, n, sl = P.bl * 0.55 + 0.04, big = clamp((P.rn - 0.5) * 2, 0, 1), rn = clamp((P.rn - 0.1) * 1.2, 0, 1), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), l;
  if (!R) { R = s.rn = []; for (i = 0; i < 170; i++) R.push({ x: hsh(i * 3.3) * 170 - 40, y: hsh(i * 5.1) * 70 + 1e-9, r: hsh(i * 1.9), k: -1, b: 1e-9, g: 44.5 + hsh(i * 9.7) * 19 }); for (i = 0; i < 170; i++) R[i].k = kind(R[i].r, rn, hl, st, fk); }
  if (rn + hl + st + fk < 0.005 && s.dry > 4) return; s.dry = rn + hl + st + fk < 0.005 ? (s.dry || 0) + dt : 0;
  var cr = mix(hue(16, 4), [255, 255, 255], 0.3), cs = hue(9, 5), rp = hue(12, 5), wtr;
  for (i = 0; i < 170; i++) { q = R[i];
    if (q.b > 0.001) { q.b += dt; a = q.b / 0.55; if (a > 1) { q.b = 1e-9; q.y = -3 - 16 * hsh(i * 2.9 + k.t); q.x = hsh(i * 3.3 + k.t) * 150 - 14; q.k = kind(q.r, rn, hl, st, fk); } else { x = clamp(Math.floor(q.x), 0, 127); if (G.wt[(q.g | 0) * W + x] <= P.fl) { splash(q.x, q.g, a, 4, cs); } else { x = q.x + (hsh(i) - 0.5) * 10 * a; y = q.g - 6 * Math.sin(a * PI); px(x, y, cs); px(x + 1, y, cs); } } continue; }
    n = q.k; if (n < 0) { q.y += dt * 60; if (q.y > 64) { q.y = -3 - 20 * hsh(i * 2.2); q.k = kind(q.r, rn, hl, st, fk); q.x = hsh(i * 3.3 + k.t) * (150 + 40 * sl) - 14 - 40 * sl; } continue; }
    q.y += dt * (n === 0 ? 64 + 26 * q.r + 14 * big : n === 1 ? 62 : n === 2 ? 34 + 12 * hsh(i * 1.3) : 7 + 5 * hsh(i * 1.3)); q.x += dt * (n === 0 ? 70 : n === 1 ? 12 : n === 2 ? 16 : 7 + 20 * P.bl) * (sl + (n === 3 ? 0.1 : 0)); x = q.x; y = q.y;
    if (y > q.g || y > 64) { if (n === 1 && y <= 66) { q.b = 0.01; continue; } if (n === 0) { wtr = x > 0 && x < 127 && G.wt[(q.g | 0) * W + (x | 0)] <= P.fl; if (wtr || i & 1) { px(x - 1, q.g, rp, 0.8); px(x + 1, q.g, rp, 0.8); if (big > 0.5) px(x, q.g - 1, rp, 0.8); } } q.y = -3; q.x = hsh(i * 3.3 + k.t) * (150 + 60 * sl) - 14 - 60 * sl; q.k = kind(q.r, rn, hl, st, fk); continue; }
    if (n === 0) { l = 3 + 3 * big; for (a = 0; a < l; a++) px(x - a * sl * 0.9, y - a, cr, (0.62 + 0.2 * big) * (1 - a / l * 0.6)); }
    else if (n === 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, cs); px(x + 1, y + 1, cs, 0.8); }
    else if (n === 2) { px(x, y, cs); px(x - 0.3, y - 1, i % 3 ? cr : cs, 0.75); if (i % 3 === 0) px(x + 1, y, cs, 0.8); }
    else { x += Math.sin(k.t * 0.9 + i) * 2; px(x, y, cs); if (i % 3 === 0) { px(x + 1, y, cs, 0.9); px(x, y + 1, cs, 0.9); } } }
  /* the pool is stippled: rings everywhere, opening and gone */
  a = Math.max(rn, hl * 0.6, st * 0.6); if (a > 0.03) for (i = 0; i < 34; i++) { if (hsh(i * 6.1) > a) continue; n = k.t * (1.1 + 0.4 * hsh(i * 2.7)) + hsh(i * 9.1); y = Math.floor(n); n -= y; x = 40 + hsh(y * 1.7 + i * 11.3) * 78; y = Math.floor(47 + hsh(y * 3.1 + i * 7.9) * 13); if (G.wt[y * W + (x | 0)] > P.fl) continue; l = 0.6 + n * 3; a = (1 - n) * 0.75; px(x - l, y, rp, a); px(x + l, y, rp, a); if (n > 0.25) { px(x - l + 1, y + 1, rp, a * 0.7); px(x + l - 1, y + 1, rp, a * 0.7); if (n > 0.6) px(x, y + 1, rp, a * 0.6); } }
}
/* husks and straw stream past in a gale */
function chaff(k, s) { var i, n, x, y, a = clamp((P.bl - 0.35) * 1.5, 0, 1); if (a < 0.05) return; for (i = 0; i < 9; i++) { if (i / 9 > a) continue; n = m1(k.t * (0.2 + 0.05 * hsh(i * 3.1)) + hsh(i * 5.7), 1); x = -6 + n * 142; y = 26 + 30 * hsh(i * 8.3) + 4 * Math.sin(n * 11 + i); pq(x, y, i % 3 ? 14 : 13, 4); pq(x + 1, y + (Math.floor(k.t * 3 + i) & 1), i % 3 ? 14 : 13, 4); if (i % 2) pq(x + 2, y + (Math.floor(k.t * 3 + i) & 1), i % 3 ? 14 : 13, 3); } }

W3.add({ id: 'oasis', name: 'Oasis', how: 'A deep blue-green spring between tall date palms at the foot of a sandstone cliff, a thin fall, light nets under the overhang, and a huge dune whose crest smokes. The pool mirrors it all: the red cliff at dusk, moon and milky way at night. Rain wakes flowers, a downpour sends falls off the cliff and a brown wadi, rare snow dusts the crests and melts, a wall of sand swallows the dunes', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.oas || (c.st.oas = {}), F; if (!G) build(); k.s = s; state(k, s, o); events(k, s);
  if (!s.sf) s.sf = STORMF.make({ id: 'oasis', x0: 0, x1: 128, y0: 0, y1: 32, top: 1, base: 20, ground: 31, free: [4, 58], light: -1, from: -1, size: 'wide' }); STORMF.step(s.sf, wt(s, 'lightning'), k.t); F = { a: s.sf.flash * 0.8 }; if (F.a < 0.02) F.a = 0;
  pals(F.a, s.wt); heaven(k, s, F); land(s); slab(s); smoke(k, s); devil(k, s); nets(k, s); falls(s); rocks(k, s);
  if (s.bow >= 0) { s.bow += k.dt; if (s.bow > 85) s.bow = -1; } s.bi = clamp(s.bi + (s.bow > 6 && s.hr === 0 ? k.dt / 7 : -k.dt / 12), 0, 1); bow(s, smooth01(s.bi, 0, 1) * HW[0]);
  shadows(k); mirror(); for (var n = 0; n < 3; n++) palm(k, s, PL[n], n);
  wadi(s); pool(s); ribbons(s); dates(k, s); steam_(k, s); wall(k, s); if (P.fg > 0.02) fogs(k, s); reeds(s); chaff(k, s); sky_(k, s);
} });
