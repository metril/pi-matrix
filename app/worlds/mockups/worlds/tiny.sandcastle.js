/* sandcastle: one enormous sandcastle on a tidal beach, seen from close to the sand: a spiral road climbs three rings of wall to a tall keep with an open belfry.
   Fixed place: sea and low sun or moon at the left behind a viaduct with a sea tower; castle in the middle and right; under the keep the water gate, in front of it the moat, then the near sand with a tide pool, a small turret and drip-sand pinnacles.
   The castle is modelled, not painted: every tower has a standing height and a heap of slid sand. Rain and breakers take it down; afterwards each calm swell runs up the moat, damp climbs the walls, and when the water drains one more layer stands, dark first, then drying to gold.
   Nobody is here: a spade and a pail were left in the sand. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
/* one entry per scene: day dusk night. 0-2 sky top, middle, low; 3 far sea, 4 near sea, 5 foam; 6 cloud light, 7 cloud dark; 8-11 sand lit, mid, shade, deep; 12 shade light, 13 key light */
var TB = [
  tab('1c8ce0 1c4c84 101c54|3c9cf0 3c5470 1c3c5c|1c68d8 74284c 241450|98a4b4 5c4c70 262c50|bccad0 8c5c78 142c4c|64889c 2c4c5c 14303c|545c70 40283c 201c38|3c90c4 1c5458 0c4064|7c8c98 444c60 262a42|8cb0e8 4c58a0 24307c|4c64c8 34185c 160c40|38505c 1c2830 0c1828'),
  tab('5cc0f4 88849c 24408c|80c4f8 a08490 306484|5ca4ec d0503c 4c2c78|b4bec8 946c80 3c4470|dce4e2 e0ac90 507088|8ca8b4 5c7c78 24505c|7c8494 704854 383058|78bcdc 5c8c7c 1c6480|9ca8b0 74707c 3c4260|b4d0f4 8c80bc 3c54a4|94a0e8 843c80 30206c|60787c 40443c 1c3040'),
  tab('c4f0ec ffc07c 4c84b8|d0f0f4 ffb8a0 6ca8b0|c8e8f0 ffa040 9464a0|d4d8d8 e8a088 646c94|ecf0ea fccca0 7494a4|b8ccc8 c8cc94 4c8080|b4b4ac c0806c 645478|d4f0e4 e8e88c 60b0b0|bcc4c4 b8a8a4 646884|e0ecfa f4c0c8 7c94d4|ffe0c8 ff8c70 7048a0|c0c89c f09048 4c6c70'),
  tab('1878b4 6c5c80 182c68|1c6cb8 4c5c7c 1c4c70|1050a8 742c50 2c1c58|74889c 604c70 283458|b8c8cc c09890 48647c|4c747c 30505c 183844|645c5c 4c2c3c 28243c|1c7c9c 1c6464 104c68|68808c 4c5468 2c3450|5c8cc0 545898 283c84|3c74b8 4c2460 201850|34545c 1c3c48 10202c'),
  tab('4cc4cc d88c80 345c98|50b4d4 a88c98 387c94|2c98cc c4583c 583c84|94a8b0 987484 404c74|ccd8d6 dcb098 5c7c90|74a098 6c9084 2c5c64|8c7c70 7c4c4c 403850|48b4bc 6cac8c 288088|8ca0a4 7c7c88 444c68|90bcdc a08cbc 4460a8|70b4d0 a04c78 403078|5c7c78 5c7468 20404c'),
  tab('fcfff4 ffe0b0 b4d4f8|fcffff ffdcc8 b8e4e8|ffffff ffd080 d0b4ec|eceeec f0c8b8 a4acd0|f6f8f2 fce4c4 a8c4d0|dce8e0 e4e8b8 90c0bc|d0c4b4 d0a084 9c88ac|fcfffc f4fcb8 a8ece4|e4eaea d4ccc8 a4a8c4|ffffff fce0e0 bcd0fc|fff4e0 ffb894 b098e4|e8ecd4 f0d0a8 90b4b4'),
  tab('fcffff ffc89c 6c84c0|ffffff ffc8a8 88c0c8|f8fcff ffb468 a07cc0|dcdfe2 c89c9c 606890|f4f6f2 fcd4b0 86a6b4|a4b4bc 7c8c84 3c646c|848894 805460 4c4468|cce4e8 a4c4a4 5498a0|bcc4c8 948c94 5a607c|f0f6ff d8b4d0 7c90d0|fffaf0 ffc498 a894e4|a8b0a4 988068 4c6468'),
  tab('b0d8f0 c07888 344c8c|a4c0dc 9c6c88 3c6c8c|98c8ec b84c50 5c3c80|a0a8b8 745874 384068|c8d4d6 d8a898 587890|6c8090 445c64 204450|4c5464 482c40 28243c|7ca4b8 4c7c74 206070|7c8894 545868 343a56|b8c8e4 7c74b0 4058a0|7078c0 70346c 3c2c70|34444c 2c2c30 142430'),
  tab('fff4c8 ffcc80 b8c4f8|fff0c0 ffc89c a8dce4|fff8d0 ffb850 d0b0f0|e8dcc0 e4ac94 a0a4d0|f4ecd8 fcd4a4 a4bcd0|e8dcb8 dccc98 8cbcbc|ecd8b8 ecb48c a8a0d0|fffce0 ecf098 90dcd8|c8c4b8 b4a4a0 9498b8|fcf8f0 f8ccc4 b4c8fc|fff0c4 ffa078 b094e8|c8b890 e8a060 7ca0a0'),
  tab('f4c880 d07470 6c74bc|f0bc74 b87480 5c8ca8|fcc864 d05848 8860b0|ccb494 a87480 64689c|e4d4b8 dca48c 7490a8|b89c78 8c8c70 508084|a88874 a06860 6c6090|ecc890 94ac7c 4c98a0|a0988c 7c7480 60648c|dcd4d4 b08cb0 7488cc|f4c48c b8587c 7454b0|94805c 905c48 487074'),
  tab('c88860 844474 403c84|bc7c60 6c4874 345878|d08c50 803058 543478|9c8478 663c66 40406c|c4b4a4 b47c84 587090|74666c 505468 30506c|645468 643848 403460|a88868 4c6c6c 2c6478|746c70 54486c 3e4064|a4a0b4 74609c 4c5ca0|b87c74 6c3068 4c3080|60544c 502c3c 284450'),
  tab('8c5454 4c2c5c 28245c|845054 402c5c 203c5c|94543c 501c48 341c58|74605c 3c264a 2a2a50|a4948c 885c70 405474|483c44 30304c 1c3040|3c2c3c 382038 241c3c|745c54 2c484c 1c4458|50484c 383048 2a2a48|747490 4c3c70 30387c|7c4c5c 441c50 301c5c|3c343c 301c30 182c38'),
  tab('b0a8d0 a06c98 5c64b0|a8a8d4 8c70a0 5080a0|a4a0d4 a8547c 7454a8|b4b4c4 947894 5c6494|c8d0d4 c89898 6c88a0|8c98a4 6c8088 406c78|787484 784c64 504870|a0b8cc 6c9490 3c8090|909ca8 746c84 545c80|bccce8 9080bc 5c74bc|a8a0d8 904c90 6448a4|78848c 604c58 3c6070'),
  tab('fff8e4 ffc890 b4c4f8|fff4e0 ffc4a8 acdce4|fff8dc ffb060 ccb0f0|e4e0d8 e8b8a8 a0a8d4|f0eee4 fcd8b4 a8c0d4|ccd4cc c4c8a0 84b0b0|b8b0a4 c08c78 8c80a8|f8fff4 e4f0a8 98dcdc|d0d4d0 c0b0ac 989cbc|fcfcff fcd4d4 b8ccfc|fff0d8 ffa888 b4a0ec|ccd0b4 f0a870 80a8a8')];
var NC = TB.length;
/* levels per scene: am waves, td tide, oc overcast, cu clouds, wi wisps, th thundercloud, ms storm mass, fg fog, ra rain, hl hail, sl sleet, fk flakes, sn snow lying, ic ice, pk hail pits, so soft edges, gu gullies, wt wet sand, wn wind, mu muddy flood, bw breakers */
var LV = {
  am: [0.45, 0.6, 1, 0.12, 0.1, 0.4, 0.55, 0.6, 0.5, 0.15, 0.15, 1.6], td: [0.42, 0.46, 0.6, 0.1, 0.22, 0.4, 0.62, 0.42, 0.3, 0.16, 0.36, 0.86],
  oc: [0, 0, 0, 1, 0.4, 1, 1, 0.5, 1, 0.75, 0, 0.6], cu: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], wi: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], th: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], ms: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
  fg: [0, 0, 0, 0, 1, 0.08, 0.2, 0, 0.1, 0.06, 0, 0.06], ra: [0, 0, 0, 0, 0, 0.42, 1, 0, 0.12, 0, 0, 0.7], hl: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], fk: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
  sn: [0, 0, 0, 0, 0, 0, 0, 0, 0.3, 1, 0, 0], ic: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0.45, 0, 0], pk: [0, 0, 0, 0, 0, 0.3, 0.2, 1, 0.1, 0, 0, 0.1], so: [0, 0, 0.25, 0, 0, 0.45, 1, 0.2, 0.5, 0.2, 0, 0.85], gu: [0, 0, 0, 0, 0, 0.7, 1, 0, 0.25, 0, 0, 0.6],
  wt: [0, 0, 0, 0.12, 0.2, 0.75, 1, 0.1, 0.7, 0.3, 0, 0.95], wn: [0.02, 0.05, 1, 0.02, 0, 0.05, 0.05, 0.1, 0.15, 0.02, 0.02, 0.55], mu: [0, 0, 0, 0, 0, 0.12, 1, 0, 0, 0, 0, 0.25], bw: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], mi: [0.12, 0.1, 0, 1, 0.3, 0.75, 0.5, 0.25, 0.6, 0.05, 0.3, 0.4] };
/* wait, seconds up, seconds down */
var LT = { am: [0.5, 10, 9], td: [1, 13, 13], oc: [0.3, 9, 9], cu: [0.5, 10, 9], wi: [0.5, 9, 9], th: [0.5, 11, 10], ms: [0.3, 10, 10], fg: [0.5, 11, 11], ra: [3.4, 8.5, 7], hl: [3.4, 8, 5], sl: [3.4, 8, 6], fk: [3.4, 8, 5.5], sn: [6, 13, 13], ic: [6, 11, 9], pk: [4.5, 9, 12], so: [5, 12, 14], gu: [5, 13, 14], wt: [4.2, 9, 13], wn: [0.5, 7, 7], mu: [6, 11, 10], bw: [4, 9, 8], mi: [2, 11, 11] };
var LK = Object.keys(LV);
/* what stands of each part: 0 keep, 1 bucket tower, 2 slim tower, 3 lantern tower, 4 flying bridge, 5 sea tower, 6 viaduct, 7 outer wall */
var STAND = [
  [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 0.82, 1, 1, 1, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 0.8, 1, 1, 1, 1, 1],
  [0.8, 0.5, 0.3, 0.4, 0, 0.6, 0.72, 0.9], [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 0.8, 1, 1, 1, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1], [1, 0.82, 0.5, 0.7, 0, 0.18, 0.12, 0.5]];
var FALLAT = [9, 7, 5, 8, 6.5, 6, 7.5, 7];

/* ---- smooth tileable noise and grain ---- */
var FBZ = W * H, NZ = (function () { var n = new Float32Array(256 * 64), x, y, i, o = [], q; for (i = 0; i < 14; i++) o.push([1 + Math.floor(hsh(i * 3.7) * 9), 1 + Math.floor(hsh(i * 5.9) * 5), hsh(i * 7.1) * 6.283, 0.6 + 0.5 * hsh(i * 9.7)]);
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = 0; for (i = 0; i < 14; i++) q += Math.sin((x * o[i][0] / 256 + y * (i & 1 ? 1 : -1) * o[i][1] / 64) * 6.283185 + o[i][2]) * o[i][3]; n[y * 256 + x] = clamp(0.5 + q / 9, 0, 1); } return n; })();
function nz(x, y) { return NZ[((y + 6400 | 0) & 63) * 256 + ((x + 8192 | 0) & 255)]; }
/* cloud stuff, tileable 256 x 64: how thick, and how lit from the upper left */
var CD = new Float32Array(256 * 64), CL9 = new Float32Array(256 * 64); (function () {
  function v(x, y, px9, py, sd) { var i = Math.floor(x), j = Math.floor(y), u = x - i, w = y - j, a; u = u * u * (3 - 2 * u); w = w * w * (3 - 2 * w); function g(a, b) { return hsh(((a % px9) + px9) % px9 * 7.13 + ((b % py) + py) % py * 41.7 + sd); } a = g(i, j) + (g(i + 1, j) - g(i, j)) * u; return a + (g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * u - a) * w; }
  var x, y, q, wx; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { wx = v(x / 16, y / 8, 16, 8, 3) * 9; q = v((x + wx) / 32, y / 12.8, 8, 5, 11) * 0.5 + v((x + wx) / 12.8, y / 6.4, 20, 10, 23) * 0.27 + v(x / 5.12, (y + wx * 0.3) / 3.2, 50, 20, 37) * 0.15 + v(x / 2.56, y / 2, 100, 32, 51) * 0.08; CD[y * 256 + x] = clamp((q - 0.5) * 1.75 + 0.5, 0, 1); }
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = 0; [[2, 2, 0.6], [4, 5, 0.4]].forEach(function (d) { q += (CD[y * 256 + x] - CD[((y + 64 - d[1]) & 63) * 256 + ((x + 256 - d[0]) & 255)]) * d[2]; }); CL9[y * 256 + x] = clamp(0.5 + q * 1.5 + (CD[y * 256 + x] - 0.5) * 0.35, 0, 1); }
})();
function cdn(x, y) { return ((y + 6400 | 0) & 63) * 256 + ((x + 8192 | 0) & 255); }
var GR = new Float32Array(FBZ), PIT = new Float32Array(FBZ), GUL = new Float32Array(FBZ).fill(9), UPN = new Float32Array(FBZ), GE = new Float32Array(FBZ), HZ = 46;
(function () {
  var x, y, i, p, q, e, m;
  for (p = 0; p < FBZ; p++) { x = p % W; y = p / W | 0; GR[p] = (hsh(p * 1.37) - 0.5) * 0.09 + (hsh(Math.floor(x / 2) * 3.1 + y * 17.7) - 0.5) * 0.06; UPN[p] = 0.42 + 0.5 * nz(x * 5, y * 4) + 0.22 * (hsh(p * 2.3) - 0.5); }
  /* hail craters: dark cup, light lower rim, spaced by hand of a grid */
  for (y = 3; y < 64; y += 4) for (x = 2; x < W - 3; x += 5) { q = x + Math.floor(hsh(x * 3.3 + y) * 4); e = y + Math.floor(hsh(x + y * 5.1) * 3); if (e > 62 || q > 125) continue; p = e * W + q; PIT[p] -= 0.42; PIT[p + 1] -= 0.3; PIT[p + W] += 0.2; PIT[p + W + 1] += 0.26; }
  /* gullies: each starts at a height and wanders down, wider below */
  for (i = 0; i < 30; i++) { x = 40 + hsh(i * 4.3) * 84; y = 20 + Math.floor(hsh(i * 7.9) * 22); m = hsh(i * 2.9); for (e = 0; e < 26 && y + e < 57; e++) { x += (nz(i * 31 + e * 5, i * 7) - 0.5) * 1.6; p = (y + e) * W + Math.round(x); if (GUL[p] > m) GUL[p] = m * 0.8 + e * 0.006; if (e > 9 && GUL[p + 1] > m) GUL[p + 1] = m * 0.8 + 0.3; } }
  /* height of the beach: rises towards us and to the right; moat and channel cut in */
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { p = y * W + x; e = 0.1 + (y - 47) / 17 * 0.66 + (nz(x * 2.2, y * 5) - 0.5) * 0.16; e += smooth01(x, 42 + (y - 58) * 0.8, 58 + (y - 58) * 0.8) * 1.3; if (y < 56) e += smooth01(x, 36, 44) * 1; if (x > 12 && x < 44) { q = 56.6 + 0.5 * Math.sin(x * 0.13); m = Math.abs(y - q) / (2.2 + (44 - x) * 0.06); if (m < 1) e = Math.min(e, 0.02 + 0.3 * m * m + (44 - x) * 0.012); }
    if (x >= 44) { /* moat: narrow by the spit with the toys, wide before the gate, narrow again behind the turret; the near sand rises gently from it */
      q = 59.4 + 5.2 * smooth01(x, 62, 70) - 1.4 * smooth01(x, 86, 92) - 4.6 * smooth01(x, 96, 104) + 0.5 * Math.sin(x * 0.5); if (y < q) { m = Math.abs(y - (56 + q) / 2) / ((q - 55) / 2); e = 0.02 + 0.3 * m * m; } else e = Math.min(1.35, 0.36 + (y - q) * 0.13 + smooth01(x, 98, 112) * 0.3 + (nz(x * 3, y * 7) - 0.5) * 0.1);
      m = Math.pow((x - 98.5) / 5.6, 2) + Math.pow((y - 62) / 1.7, 2); if (m < 1.3 && y > 59) e = Math.min(e, 0.3 * m - 0.12); }
    GE[p] = e; }
})();

/* ---- the castle model: raster of material, light from the front left, light from the low sun behind, readiness for snow ---- */
var MT = new Uint8Array(FBZ), FR = new Uint8Array(FBZ), FRO = 0, LA = new Float32Array(FBZ), LR = new Float32Array(FBZ), UPT = new Float32Array(FBZ), WID = new Uint8Array(FBZ), CX0 = new Int16Array(H), CX1 = new Int16Array(H);
var INL = ['#fff4ec', '#ffb8b0', '#58d8c0', '#88c8f8', '#ffd070'].map(function (h) { return C(h).slice(); });
/* candle places: x, y, sheltered, order of lighting; filled by the model, so that a fallen tower has none */
var WN = 64, WX = new Float32Array(WN), WY = new Float32Array(WN), WK = new Uint8Array(WN), WO = new Float32Array(WN), WU = new Uint8Array(WN);
(function () { for (var i = 0; i < WN; i++) WO[i] = hsh(i * 5.77 + 1); })();
/* lights are lit from the gate up along the road to the belfry */
function order9() { for (var i = 0; i < WN; i++) if (WU[i]) WO[i] = i === 40 ? 0.02 : i === 2 ? 0.7 : clamp(0.05 + (57 - WY[i]) / 48 * 0.62 + 0.26 * hsh(i * 5.77 + 1), 0.03, 0.97); }
function shA(u) { var d = -0.62 * u + 0.78 * Math.sqrt(Math.max(0, 1 - u * u)); return 0.2 + 0.7 * (d > 0 ? d : 0); }
function shR(u) { return 0.3 - 0.07 * u + 0.75 * smooth01(-u, 0.4, 0.95); }
function put(x, y, a, r, up) { if (x < 0 || x >= W || y < 0 || y >= H) return; var p = y * W + x; MT[p] = 1; FR[p] = FRO; LA[p] = a; LR[p] = r; UPT[p] = up; }
function dark(x, y, a) { if (x < 0 || x >= W || y < 0 || y >= H) return; var p = y * W + x; if (MT[p]) { LA[p] -= a; LR[p] -= a * 0.4; } }
function win(id, x, y, w, h, shel) { x = Math.round(x); y = Math.round(y); var i, j, p, any = 0; for (j = 0; j < h; j++) for (i = 0; i < w; i++) { if (h > 2 && w > 2 && j === 0 && (i === 0 || i === w - 1)) continue; if (x + i < 0 || x + i >= W) continue; p = (y + j) * W + x + i; if (MT[p] === 1) { MT[p] = 2; WID[p] = id; any = 1; } } if (any) { for (i = 0; i < w; i++) { p = (y + h) * W + x + i; if (MT[p] === 1) { LA[p] += 0.22; LR[p] += 0.12; UPT[p] = 0.2; } } p = y * W + x + w; if (MT[p] === 1) LA[p] += 0.12; WX[id] = x + w / 2; WY[id] = y + h / 2; WK[id] = shel; WU[id] = 1; } }
function hole(x, y, w, h) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) { if (h > 2 && w > 2 && j === 0 && (i === 0 || i === w - 1)) continue; var p = (y + j) * W + x + i; if (MT[p] === 1) MT[p] = 0; } }
function gem(x, y, c) { var p = Math.round(y) * W + Math.round(x); if (MT[p] === 1) { MT[p] = 3; WID[p] = c; } }
/* a ring of wall whose upper edge is the climbing road */
function ring(cx, w, yb, yl, yr, bul, bat, er, so, sd) {
  var x, y, u, t, hw, ym = Math.min(yl, yr) - bul - 3, d, a, rr, X0 = Math.max(0, Math.floor(cx - w - bat * 14)), X1 = Math.min(W - 1, Math.ceil(cx + w + bat * 14)), ang, f, e, mer = so < 0.62 ? (so < 0.3 ? 2 : 1) : 0, up;
  for (x = X0; x <= X1; x++) { u = clamp((x + 0.5 - cx) / w, -1, 1); t = yl + (yr - yl) * (u + 1) / 2 - bul * (1 - u * u); if (er > 0.01) { e = smooth01(1 - u, 0.1, 1.3); t += er * (2 + 9 * e + 5 * nz(x * 6 + sd, 9)); } t = Math.round(t); if (t > yb) t = yb;
    if (mer && er < 0.3 && ((x + sd) & 3) < 2 && Math.abs(u) < 0.985) for (y = 1; y <= mer; y++) { put(x, t - y, shA(u) + (((x + sd) & 3) ? -0.12 : 0.16), shR(u) + ((x + sd) & 3 ? 0 : 0.22), 0.12); }
    for (y = 1; y < 5; y++) dark(x, t - y - mer, 0.17 - y * 0.03);
    for (y = t; y <= yb; y++) { d = y - t; hw = w + bat * d; rr = (x + 0.5 - cx) / hw; if (rr <= -1 || rr >= 1) continue; ang = Math.asin(rr); a = shA(rr); f = (ang * 5.4 + 40 + sd * 0.17) % 1; up = 0.3 + (d < 2 ? d * 0.12 : 0.3); if (d === 0) { a = Math.max(a, 0.62) + 0.3 * (1 - so * 0.4); e = shR(rr) + 0.34; up = 0.05; } else { e = shR(rr); if (d === 1) a += 0.06; if (f < 0.2 && d > 1) { a += 0.11 * (1 - so); e += 0.05; } else if (f < 0.34 && d > 1) a -= 0.13 * (1 - so); if (d > 2 && (d + sd) % 5 === 0) a -= 0.07; a -= Math.min(0.12, d * 0.008); } put(x, y, a, e, up); } }
}
/* a round tower from a list of half widths, top first; b = how much stands, q = heap of slid sand round its foot */
function tower(cx, yb, P, b, lean, wear, so, sd, sha) {
  var n = P.length, j, y, hw, v, x, u, dx, xa, xb, cut = n - Math.round(n * b), heap = (1 - b) * n * 0.42, hh, a, e, top, prev = 0, c, up, br;
  /* its shadow falls to the right on what stands behind */
  if (sha) for (j = cut; j < n; j++) { y = yb - n + 1 + j + 2; xa = Math.round(cx + P[j]); for (x = xa; x < xa + sha; x++) dark(x, y, 0.2 - 0.02 * (x - xa)); }
  for (j = 0; j < n; j++) { y = yb - n + 1 + j; v = 1 - j / n; hw = j < cut ? 0 : P[j]; dx = lean * v * v; if (wear > 0.01) hw *= 1 - wear * 0.34 * v * (0.7 + 0.6 * nz(sd * 9, j * 5)); if (j >= cut && b < 0.97 && j - cut < 3) hw = Math.max(0.6, hw * (0.45 + 0.2 * (j - cut)));
    if (heap > 0.8 && n - j <= heap) { hh = (P[n - 1] + 2 + 4 * (1 - b)) * Math.sqrt(1 - (n - j - 1) / heap); if (hh > hw) { hw = hh + 0.8 * (nz(j * 9, sd) - 0.5); dx = 0; } } if (hw < 0.3) { prev = hw; continue; }
    c = cx + dx; xa = Math.round(c - hw); xb = Math.max(xa + 1, Math.round(c + hw)); br = j < cut + 1 || hw > prev + 0.6; top = br && j < n - 1;
    for (x = xa; x < xb; x++) { u = (x + 0.5 - c) / Math.max(hw, 0.5); u = clamp(u, -0.97, 0.97); a = shA(u); e = shR(u); up = 0.52 + 0.3 * v * 0; if (top && Math.abs(x + 0.5 - c) >= prev - 0.6) { a = Math.max(a, 0.6) + 0.26 * (1 - so * 0.5); e += u < 0.3 ? 0.32 : 0.12; up = 0.06; } else if (j && P[j - 1] > P[j] + 0.6 && j > cut) { a -= 0.26; e -= 0.1; up = 0.9; } if (hw < 1.3) { a = x === xa ? 0.9 : 0.4; e = x === xa ? 0.85 : 0.35; up = 0.3; } put(x, y, a, e, up); } prev = hw; }
}
function stands(b, n, j) { return j >= n - Math.round(n * b) + 1; }
/* half widths, top first */
var KEEP = [0.5, 0.5, 1, 1, 1.5, 2.2, 3.2, 4.4, 5.6, 4.6, 4.6, 4.6, 4.6, 6, 5.2, 5, 5, 5, 5.2, 5.4, 5.6, 5.8, 6.2], BUCK = [4.6, 5, 4.9, 4.8, 4.6, 4.4, 3.4, 3.4, 3.5, 3.5, 3.6, 3.6, 3.7, 4.6, 3.8, 3.9, 4, 4.1, 4.2, 4.3, 4.4, 4.6, 4.8, 5, 5.2], SLIM = [0.5, 0.5, 0.9, 1, 1.4, 1.6, 2, 2.4, 2.8, 2, 2, 2, 3.2, 2.2, 2.2, 2.2, 2.3, 2.3, 2.4, 2.4, 2.5, 2.6, 2.8, 3, 3.2],
  LANT = [0.5, 0.9, 1.5, 2.4, 1.6, 1.6, 1.6, 3.2, 2.6, 2.6, 2.6, 2.6, 3.8, 3, 3, 3, 3.1, 3.2, 3.3, 3.4, 3.6, 3.8, 4, 4.2, 4.4], SEAT = [4.4, 4.8, 4.7, 4.6, 4.4, 4.2, 3.6, 3.6, 3.7, 3.8, 3.9, 4, 4.1, 5, 4.2, 4.3, 4.5, 4.7, 4.9, 5.1, 5.4], GAT = [3.2, 3.6, 3.5, 3.4, 3, 3, 3, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.8];
var KX = 74, KY = 22, BX = 97, BY = 37, SX = 58, SY = 41, DX = 113, DY = 48, EX = 107, EY = 61, TX5 = 20, TY5 = 54;
function merlons(cx, y, w, lean) { for (var x = Math.round(cx - w + lean); x < Math.round(cx + w + lean); x++) if (((x - Math.round(cx - w + lean)) % 3) < 2) put(x, y, shA((x + 0.5 - cx) / w) + 0.1, shR((x + 0.5 - cx) / w) + 0.2, 0.05); }
/* the flutes of a bucket mould */
function flutes(cx, y0, h, w, a) { for (var y = y0; y < y0 + h; y++) for (var x = Math.round(cx - w); x < Math.round(cx + w); x++) { var p = y * W + x; if (x >= 0 && MT[p] === 1) { LA[p] += (((x - Math.round(cx - w)) & 1) ? -0.16 : 0.1) * a; LR[p] += ((x - Math.round(cx - w)) & 1 ? -0.06 : 0.05) * a; } } }
function viaduct(b, so) {
  var x, y, d, a, top, i; for (x = 23; x < 46; x++) { d = 41 - Math.round((x - 23) * 0.06) - (so < 0.5 && (x & 3) < 2 ? 1 : 0); i = b > 0.97 ? 0 : Math.max(0, (1.05 - b) * 13 * (0.35 + 1.2 * nz(x * 7, 21)) + ((x > 27 && x < 40) ? (1 - b) * 8 : 0)); top = Math.min(53, Math.round(d + i));
    for (y = top; y < 54; y++) { a = Math.abs((x + 0.5 - 24.5) % 7 - 3.5); if (y > 43 && i < 5 && x > 24 && x < 45 && a < 2.4 && (y > 44 || a < 1.4)) continue; put(x, y, y === top ? 0.95 : y < 44 ? 0.72 - (y - top) * 0.05 : ((x - 24) % 7 === 0 ? 0.9 : 0.42), y === top ? 0.8 : y > 43 && (x - 24) % 7 === 0 ? 0.62 : 0.24, y === top ? 0.05 : 0.6); } }
}
function bridge(b) { if (b < 0.02) return; var x, y, n = Math.round(6 * b); for (x = 101; x < 111; x++) { if (x >= 101 + n && x < 111 - n) continue; for (y = 28; y < 33; y++) { if (y > 29 && Math.pow((x + 0.5 - 106) / 4.6, 2) + Math.pow((y - 33.5) / 4, 2) < 1) continue; put(x, y, y === 28 ? 0.95 : 0.5 - (y - 28) * 0.05, y === 28 ? 0.7 : 0.3, y === 28 ? 0.04 : 0.6); } } }
/* the sand turret on the near bank: each swell leaves one more storey, a later one takes it; e = 0..3 */
var EH = 5;
function halo9(x0, x1, y0, y1) { for (var y = y0; y <= y1; y++) for (var x = x0; x <= x1; x++) { var d = Math.max(0, x0 + 2 - x, x - x1 + 3, y0 + 2 - y); dark(x, y, 0.24 - d * 0.07); } }
function turret(e, q) {
  if (e > 0.2) halo9(EX - 6, EX + 7, Math.round(EY - e * EH) - 2, 56);
  var i, j, y, x, hw, n = Math.floor(e + 1e-6), f = e - n, u, h, base = EY; if (q > 0.02) for (j = 0; j < Math.round(4.6 * q); j++) { hw = (5 + 2.6 * q) * Math.sqrt(1 - j / (4.6 * q + 0.4)); for (x = Math.round(EX - hw); x < Math.round(EX + hw); x++) { u = clamp((x + 0.5 - EX) / hw, -0.96, 0.96); put(x, base - j, shA(u) + (j === Math.round(4.6 * q) - 1 ? 0.15 : 0), shR(u) + 0.08, j > 2 ? 0.1 : 0.4); } }
  for (i = 0; i < 3; i++) { h = i < n ? EH : i === n ? Math.round(EH * f) : 0; for (j = 0; j < h; j++) { y = base - i * EH - j; hw = 4.7 - i * 0.7 - (j > 0 ? 0.25 : 0) - (j > 3 ? 0.1 : 0); for (x = Math.round(EX - hw); x < Math.round(EX + hw); x++) { u = (x + 0.5 - EX) / hw; put(x, y, shA(u) + (j === h - 1 ? 0.22 : ((x - Math.round(EX - hw)) & 1) ? -0.12 : 0.07) - (j === 0 ? 0.16 : 0), shR(u) + (j === h - 1 ? 0.22 : 0), j === h - 1 ? 0.05 : 0.5); } } }
  if (n === 3 && f < 0.01) for (x = EX - 3; x < EX + 4; x += 2) put(x, base - 15, 0.95, 0.75, 0.05);
}
/* the water gate in the middle of the picture, under the keep: two fluted towers, a curtain with a scallop shell over the arch, sea glass and cockles pressed into the sand */
var GX = 76, GY = 57, GTW = [5, 5.6, 5.5, 5.4, 5.2, 4.6, 4.5, 4.5, 4.6, 4.6, 4.7, 4.8, 4.9, 5, 5.1, 5.3, 5.6];
var SHELL = ['.www.', 'wpwpw', '.wpw.'];
function gate(b, so) {
  var x, y, i, d, t = clamp(0.2 + 0.8 * b, 0, 1), top = 45 + Math.round((1 - b) * 15), n = GTW.length;
  for (i = 0; i < 2; i++) halo9(GX - 18, GX + 20, GY - Math.round(n * t) - 3, 56);
  for (x = GX - 6; x < GX + 6; x++) { d = b > 0.97 ? 0 : Math.round((nz(x * 9, 40) - 0.3) * 8 * (1 - b)); for (y = Math.max(top + d, 44); y <= GY; y++) { i = y - top - d; put(x, y, i === 0 ? 0.98 : 0.7 - i * 0.012 + (x < GX - 3 ? -0.12 : 0), i === 0 ? 0.7 : 0.34, i === 0 ? 0.05 : 0.55); } }
  if (b > 0.97 && so < 0.7) for (x = GX - 4; x < GX + 5; x += 3) { put(x, 44, 0.86, 0.66, 0.05); put(x + 1, 44, 0.8, 0.6, 0.05); }
  tower(GX - 10, GY, GTW, t, 0, 0, so, 11, 0); tower(GX + 10, GY, GTW, t, 0, 0, so, 13, 4);
  if (b > 0.97) { if (so < 0.7) { merlons(GX - 10, GY - n, 5, 0); merlons(GX + 10, GY - n, 5, 0); } flutes(GX - 10, GY - n + 2, 4, 5.5, 1 - so * 0.7); flutes(GX + 10, GY - n + 2, 4, 5.5, 1 - so * 0.7); }
  for (y = 38; y <= GY; y++) for (x = GX - 16; x < GX + 16; x++) if (y > GY - n * t || Math.abs(x - GX) < 6 && y >= top) { i = y * W + x; if (Math.abs(x - GX) < 6 || Math.abs(Math.abs(x + 0.5 - GX) - 10) < 5) { LA[i] += 0.12; LR[i] += 0.05; } }
  y = Math.max(51, top + 3); if (y < GY - 3) win(40, GX - 3, y, 6, GY + 1 - y, 1);
  if (b > 0.9) { for (y = 0; y < 3; y++) for (x = 0; x < 5; x++) if (SHELL[y].charAt(x) !== '.') gem(GX - 3 + x, 47 + y, SHELL[y].charAt(x) === 'w' ? 0 : 1); }
  if (t > 0.8) { win(41, GX - 11, 48, 2, 4, 1); win(42, GX + 9, 48, 2, 4, 1); gem(GX - 14, 54, 2); gem(GX - 11, 54, 3); gem(GX - 8, 54, 2); gem(GX + 6, 54, 3); gem(GX + 9, 54, 2); gem(GX + 12, 54, 3); }
}
/* cockles in a row along the foot of the wall */
function frieze(b) { if (b < 0.6) return; for (var x = 48; x < 124; x += 6) { if (Math.abs(x - GX) < 18) continue; gem(x, 54, x % 4 ? 0 : 1); gem(x + 1, 54, x % 4 ? 0 : 1); } }
/* drip-sand pinnacles at the right end of the bank */
var PIN = [[118, 61, 17, 2.9], [124, 60, 22, 3.6], [121, 62, 12, 2.6]];
function pinnacle(i, g, lean, q) {
  var P = PIN[i], n = Math.max(3, Math.round(P[2] * g)), j, v, hw, x, xa, xb, u, c, z; for (j = 0; j < n; j++) { v = j / P[2]; hw = P[3] * (1 - v * 0.86) * (0.78 + 0.62 * hsh(i * 17 + Math.floor(j / 2) * 3.1)) + (j < 2 ? 0.8 : 0) + q * Math.max(0, 3 - j); if (j > n - 3) hw = Math.min(hw, 0.6 + (n - j - 1) * 0.5); c = P[0] + 0.5 + (hsh(i * 7 + Math.floor(j / 2)) - 0.5) * 1.1 * v + lean * v * v; xa = Math.round(c - hw); xb = Math.max(xa + 1, Math.round(c + hw)); for (x = xa; x < xb; x++) { u = clamp((x + 0.5 - c) / Math.max(hw, 0.6), -0.95, 0.95); z = (j & 1) ? 0.1 : -0.08; put(x, P[1] - j, shA(u) + z, 0.34 + shR(u) * 0.42 + z * 0.8, (j & 1) ? 0.2 : 0.55); } }
}
var GW = 0;
function model(s) {
  var P = s.L, b = s.b, so = s.qso, wl = s.lean, we = s.qwe, i, x, y, p, t; MT.fill(0); FR.fill(0); WU.fill(0); FRO = 0;
  if (b[6] > 0.02) viaduct(b[6], so);
  tower(TX5, TY5, SEAT, b[5], 0, 0, so, 3, 0); if (b[5] > 0.98) { if (so < 0.6) merlons(TX5, TY5 - 21, 4.4, 0); flutes(TX5, TY5 - 20, 6, 4.8, 1 - so * 0.7); } if (b[5] > 0.75) win(0, TX5 - 1, TY5 - 12, 2, 4, 1); if (b[5] > 0.4) win(1, TX5 - 1, TY5 - 5, 2, 3, 1);
  bridge(b[4]);
  /* keep */
  tower(KX, KY, KEEP, b[0], wl * 0.7, we * 0.5, so, 1, 0); if (b[0] > 0.7) { hole(KX - 4, 9, 3, 4); hole(KX, 9, 3, 4); WX[2] = KX; WY[2] = 11; WK[2] = 1; WU[2] = 1; } win(3, KX - 3, 15, 2, 3, 1); win(4, KX + 1, 15, 2, 3, 1); gem(KX - 1, 7, 2); gem(KX - 3, 8, 4); gem(KX + 2, 8, 2); if (b[0] < 0.95) gem(0, 0, 0);
  /* crown ring under the keep */
  ring(75, 13.5, 32, 21, 20, 1, 0.12, 0, so, 1); for (i = 0; i < 5; i++) win(5 + i, 75 + 13 * Math.sin(-0.95 + i * 0.46) - 1, 23, i === 0 || i === 4 ? 1 : 2, 3, 1);
  /* slim tower at the left shoulder */
  tower(SX, SY, SLIM, b[2], wl * 1.6, we, so, 5, 3); if (stands(b[2], 25, 10)) { win(10, SX - 1, SY - 15, 1, 3, 1); } if (stands(b[2], 25, 16)) win(11, SX - 1, SY - 8, 1, 3, 1);
  ring(78, 22, 44, 32, 24, 1.2, 0.14, 0, so, 3); for (i = 0; i < 7; i++) { t = -1.12 + i * 0.37; x = 78 + 21.6 * Math.sin(t); y = 32 - 8 * (Math.sin(t) + 1) / 2 + 2.6; win(12 + i, x - 1, y, i % 6 === 0 ? 1 : 2, 3, 1); } for (i = 0; i < 9; i++) { t = -1.2 + i * 0.29; x = 78 + 22 * Math.sin(t); gem(x, 32 - 8 * (Math.sin(t) + 1) / 2 + 8 + (i & 1), i % 3 === 0 ? 3 : i % 3); }
  /* great bucket tower at the right shoulder */
  tower(BX, BY, BUCK, b[1], wl * 1.1, we * 0.6, so, 7, 5); if (b[1] > 0.98) { if (so < 0.7) merlons(BX, BY - 25, 4.8, wl * 1.1); flutes(BX + wl, BY - 24, 6, 5, 1 - so * 0.7); } if (stands(b[1], 25, 8)) win(19, BX - 1, BY - 17, 2, 4, 1); if (stands(b[1], 25, 15)) win(20, BX - 1, BY - 9, 2, 3, 1);
  ring(81, 32, 54, 43, 33, 1.6, 0.16, 0, so, 5); for (i = 0; i < 9; i++) { t = -1.2 + i * 0.3; x = 81 + 31.6 * Math.sin(t); y = 43 - 10 * (Math.sin(t) + 1) / 2 + 2.4; if (Math.abs(x - GX) > 17 || y < 37) win(21 + i, x - 1, y, i === 0 || i === 8 ? 1 : 2, i % 3 === 1 ? 4 : 3, 1); }
  /* lantern tower at the right end of the flying bridge */
  tower(DX, DY, LANT, b[3], wl * 1.2, we * 0.7, so, 9, 0); if (stands(b[3], 25, 4)) { p = DY - 25 + 1 + 4; hole(DX - 1, p, 2, 3); WX[30] = DX; WY[30] = p + 1.5; WK[30] = 1; WU[30] = 1; } if (stands(b[3], 25, 13)) win(31, DX - 1, DY - 11, 2, 4, 1); 
  ring(84, 43, 56, 52, 44, 1.6, 0.1, 1 - b[7], so, 4); for (i = 0; i < 8; i++) { t = -0.62 + i * 0.27; x = 84 + 42.6 * Math.sin(t); y = 52 - 8 * (Math.sin(t) + 1) / 2 + 2.4; if (Math.abs(x - GX) > 17 && (b[7] > 0.9 || i > 3)) win(32 + i, x - 1, y + (b[7] < 0.9 ? 4 : 0), 2, 3, 1); }
  tower(46, 56, GAT, 0.25 + 0.75 * b[7], 0, 0, so, 11, 3); if (b[7] > 0.98 && so < 0.7) merlons(46, 42, 3.4, 0); if (b[7] > 0.55) win(43, 45, 47, 2, 3, 1);
  frieze(b[7]); gate(b[7], so);
  FRO = 1; turret(s.e, s.eq);
  halo9(114, 127, 42, 56); for (i = 0; i < 3; i++) pinnacle(i === 0 ? 1 : i === 1 ? 0 : 2, s.pn[i === 0 ? 1 : i === 1 ? 0 : 2], wl * 0.8, 0.4 + so * 0.6);
  /* jar lanterns stand on the open road */
  JARS.forEach(function (q, n) { var y0 = q[1]; for (y = y0 - 5; y < y0 + 6; y++) if (MT[y * W + q[0]] === 1) break; if (y < y0 + 5 && Math.abs(y - y0) < 4) { WX[44 + n] = q[0] + 0.5; WY[44 + n] = y - 1; WK[44 + n] = 0; WU[44 + n] = 1; } });
  order9();
  for (y = 0; y < H; y++) { CX0[y] = 127; CX1[y] = -1; for (x = 0; x < W; x++) if (MT[y * W + x]) { if (x < CX0[y]) CX0[y] = x; CX1[y] = x; } }
}
var JARS = [[62, 29], [70, 27], [85, 24], [54, 40], [66, 38], [79, 35], [90, 33], [105, 32], [98, 45], [112, 43], [58, 50], [119, 44], [30, 40], [38, 39]];

/* ---- colours of this frame ---- */
var CUR = []; for (var q0 = 0; q0 < NC; q0++) CUR.push(new Float64Array(3)); var HW = new Float64Array(3), PL = new Float64Array(3), RN = 40, RD = new Float64Array(RN * 3), RWt = new Float64Array(RN * 3), RS = new Float64Array(RN * 3), RI = new Float64Array(RN * 3), WARM = [255, 200, 96];
function ramp(o, a, b, c, d) { var i, j, t, p, q; for (i = 0; i < RN; i++) { t = i / (RN - 1) * 3; if (t < 1) { p = a; q = b; } else if (t < 2) { p = b; q = c; t -= 1; } else { p = c; q = d; t -= 2; } for (j = 0; j < 3; j++) o[i * 3 + j] = p[j] + (q[j] - p[j]) * t; } }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function hues(s) {
  var n, h, z, a, r, g, b, u, j, c; for (n = 0; n < NC; n++) { r = g = b = 1e-7; for (h = 0; h < 3; h++) { if (HW[h] < 0.001) continue; for (z = 0; z < 12; z++) { a = s.w[z] * HW[h]; if (a < 0.001) continue; u = TB[n][z][h]; r += u[0] * a; g += u[1] * a; b += u[2] * a; } } c = CUR[n]; c[0] = r; c[1] = g; c[2] = b; }
  ramp(RD, CUR[11], CUR[10], CUR[9], CUR[8]); c = CUR[2]; var dk = mx(CUR[11], [20, 16, 40], 0.3); ramp(RWt, dk, mx(CUR[11], CUR[10], 0.6), mx(CUR[10], CUR[9], 0.4), mx(CUR[9], mx(c, [255, 255, 255], 0.35), 0.6));
  /* snow and ice take the light of the sky */
  var li = CUR[13], am = CUR[12]; ramp(RS, mx(am, [60, 90, 170], 0.4), mx(am, li, 0.12), mx(am, li, 0.72), mx(li, [255, 255, 255], 0.3 + 0.6 * HW[0])); ramp(RI, mx(CUR[11], [40, 110, 170], 0.45), mx(CUR[10], [90, 170, 220], 0.55), mx(CUR[9], [150, 215, 240], 0.55), mx(CUR[8], [225, 250, 255], 0.6));
  for (j = 0; j < 3; j++) PL[j] = (am[j] * 0.36 + li[j] * 0.7) / 255;
}
function bl(i, r, g, b, a) { fb[i] += (r - fb[i]) * a; fb[i + 1] += (g - fb[i + 1]) * a; fb[i + 2] += (b - fb[i + 2]) * a; }
function dot(x, y, c, a) { x = Math.floor(x); y = Math.floor(y); if (x < 0 || x >= W || y < 0 || y >= H) return; bl((y * W + x) * 3, c[0], c[1], c[2], a === undefined ? 1 : a); }
var TIN = {};
function tint(h) { var c = TIN[h]; if (!c) c = TIN[h] = C(h).slice(); return [Math.min(255, c[0] * PL[0]), Math.min(255, c[1] * PL[1]), Math.min(255, c[2] * PL[2])]; }
function glow(X, Y, R, c, a) { if (a < 0.01) return; var x, y, d, i, x0 = Math.max(0, Math.ceil(X - R)), x1 = Math.min(127, X + R), y1 = Math.min(63, Y + R), R2 = R * R; for (y = Math.max(0, Math.ceil(Y - R)); y <= y1; y++) for (x = x0; x <= x1; x++) { d = 1 - ((x - X) * (x - X) + (y - Y) * (y - Y)) / R2; if (d > 0) { d = d * d * a; i = (y * W + x) * 3; fb[i] += (c[0] - fb[i]) * d; fb[i + 1] += (c[1] - fb[i + 1]) * d; fb[i + 2] += (c[2] - fb[i + 2]) * d; } } }

/* ---- state ---- */
function sceneOf(o) { var n = PG.indexOf(o.page); return n >= 0 ? n : o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 20 ? 2 : o.wx === 'cloudy' ? 3 : 0; }
function hourOf(o) { return o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0; }
function lampOn(s) { return s.hr === 2 ? 1 : s.hr === 1 ? 0.72 : s.sc === 4 || s.sc === 11 ? 0.3 : 0; }
function setup(c, o) {
  var s = c.st.sandc = { t: 1e-9, sc: sceneOf(o), hr: hourOf(o), ch: 99.5, hc: 99.5, w: new Float64Array(12), w0: new Float64Array(12), h: new Float64Array(3), h0: new Float64Array(3), L: {}, b: new Float64Array(8), tb: new Float64Array(8), dr: 20.5, rp: 1e-9, fp: 1e-9, wv: 1e-9, cb: new Float64Array(WN), cg: new Float64Array(WN), lamp: 1e-9, dry: 1 + 1e-9, bow: -1.5, wet: 1e-9, e: 2 + 1e-9, eq: 1e-9, te: 3, held: 0, pn: new Float64Array(PTOP), tp: new Float64Array(PTOP), pp: 0, wsh: 0, su: 99.5, sr: 1.02, gap: 2.2, top: 49.5, yf: 70.5, rw: new Float64Array(64), fa: 1e-9, fx: 14.5, fy: 7.5, lean: 1e-9, qso: 1e-9, qwe: 1e-9, key: '', sl: 0, sun: 1e-9 }, i;
  s.w[s.sc] = s.w0[s.sc] = 1; s.h[s.hr] = s.h0[s.hr] = 1; LK.forEach(function (k) { s.L[k] = LV[k][s.sc] + 1e-9; }); for (i = 0; i < 8; i++) s.b[i] = s.tb[i] = STAND[s.sc][i]; s.lamp = lampOn(s) + 1e-9; s.dry = dryOf(s) + 1e-9; if (s.sc > 6 && s.sc < 10) s.e = 3 + 1e-9; if (s.sc === 6 || s.sc === 11) { s.e = 1e-9; s.eq = 0.5; s.pn.fill(0.45); } if (s.sc === 11) s.pp = 1;
  for (i = 0; i < 64; i++) s.rw[i] = 1e-9; s.fresh = 1; return s;
}
function dryOf(s) { return s.sc < 5 || s.sc === 10 || s.sc === 9 ? 1 : 0; }

function levels(s, dt) {
  var L = s.L, i, n, T, a, v, p; for (i = 0; i < LK.length; i++) { n = LK[i]; T = LV[n][s.sc]; if (T === L[n]) continue; a = LT[n]; if (s.ch < (T < L[n] ? Math.min(a[0], 0.6) : a[0])) continue; v = L[n]; p = Math.max(0.35, Math.max.apply(null, LV[n])); if (T > v) L[n] = Math.min(T, v + dt * p / a[1] * (0.45 + 1.1 * Math.min(1, (T - v) / p + 0.25))); else L[n] = Math.max(T, v - dt * p / a[2] * (0.4 + 1.1 * Math.min(1, (v - T) / p + 0.25))); }
  for (i = 0; i < 8; i++) { T = STAND[s.sc][i]; v = s.b[i]; if (T < v && s.ch > FALLAT[i]) s.b[i] = Math.max(T, v - dt * (0.05 + 0.12 * Math.min(1, (v - T) * 3)));  }
}
function lit(s, i) { return (i !== 40 || s.b[7] > 0.82) && s.lamp > WO[i] * 0.98 + 0.01 && (WK[i] || s.dry > 0.5) && (WK[i] && s.dry < 0.5 ? WO[i] < 0.74 : true) ? 1 : 0; }
function state(k, c, o) {
  var s = c.st.sandc || setup(c, o), dt = k.dt, sc = sceneOf(o), hr = hourOf(o), i, q, v, P; s.t = k.t;
  if (sc !== s.sc) { if (s.wet > 5 && s.sc > 4 && s.sc < 9 && sc < 2 && hr === 0) s.bow = 1e-9; else if (sc > 1) s.bow = s.bow > 5 ? 90 : -1.5; s.sc = sc; s.ch = 1e-9; } if (hr !== s.hr) { s.hr = hr; s.hc = 1e-9; }
  s.ch += dt; s.hc += dt; s.wet = sc > 4 && sc < 9 ? Math.min(20, s.wet + dt) : Math.max(0, s.wet - dt * 0.6);
  q = 1 - Math.exp(-dt * 0.5); for (i = 0; i < 12; i++) { s.w0[i] += ((i === sc ? 1 : 0) - s.w0[i]) * q; s.w[i] += (s.w0[i] - s.w[i]) * q; } for (i = 0; i < 3; i++) { s.h0[i] += ((i === hr ? 1 : 0) - s.h0[i]) * q; s.h[i] += (s.h0[i] - s.h[i]) * q; HW[i] = s.h[i]; }
  levels(s, dt); P = s.L; s.wv += dt * (0.5 + 0.5 * P.am); s.dr += dt * (0.8 + 4 * P.wn); s.rp += dt * (50 + 26 * P.ra); s.fp += dt * (6.5 + 5 * P.wn); if (s.bow >= 0) { s.bow += dt; if (s.bow > 100) s.bow = -1.5; }
  v = lampOn(s); if (Math.min(s.ch, s.hc) > 2.5) s.lamp += clamp(v - s.lamp, -dt / 5, dt / 9); v = dryOf(s); s.dry += clamp(v - s.dry, -dt / 3, dt / 6);
  for (i = 0; i < WN; i++) { v = lit(s, i); s.cb[i] += clamp(v - s.cb[i], -dt * 1.6, dt * 1.1); }
  if (s.fresh) { s.fresh = 0; GW = 0; useModel(s); for (i = 0; i < WN; i++) s.cb[i] = lit(s, i); }
  for (i = 0; i < WN; i++) { v = P.wn > 0.3 ? 1 - 0.62 * smooth01(P.wn, 0.3, 1) * smooth01(Math.sin(s.t * 1.1 - WX[i] * 0.05 - 2.2), 0.1, 0.8) : 1; s.cg[i] = s.cb[i] * v; }
  sea(s, dt); bend(s, dt); hues(s); return s;
}
/* wind leans the slim towers, damp softens every edge */
function bend(s, dt) { var P = s.L; s.lean += ((P.wn > 0.3 ? 1.9 * P.wn * (0.75 + 0.35 * Math.sin(s.t * 0.9) * Math.sin(s.t * 0.37)) : 0) - s.lean) * (1 - Math.exp(-dt * 1.4)); s.qso = Math.round(P.so * 12) / 12; s.qwe = Math.round(clamp(P.wn - 0.15, 0, 1) * 10) / 10 * (1 - P.sn); }

/* ---- sky ---- */
var SUNX = 35.5, MOONX = 38;
function skyFill() { var y, x, i, f, A, B, r, g, b; for (y = 0; y < 47; y++) { f = Math.floor(Math.min(1, Math.max(0, y - 1) / 43) * 13) / 13 * 2; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; } r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; i = y * W * 3; for (x = 0; x < W; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } } }
function heavens(s) {
  var P = s.L, op = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.th * 0.7, 0, 1), i, x, y, a, su = clamp(1 - Math.max(0, P.oc - 0.3) * 2.3 - P.fg * 0.8 - P.ms, 0, 1); s.sun = su;
  if (HW[2] > 0.3 && op > 0.05) for (i = 0; i < 46; i++) { x = Math.floor(hsh(i * 3.3 + 5) * 127); y = Math.floor(hsh(i * 8.1 + 2) * 38); if (Math.abs(x - MOONX) < 7 && Math.abs(y - 21) < 7) continue; dot(x, y, [220, 230, 255], op * smooth01(HW[2], 0.3, 1) * (0.3 + 0.5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.6 : 1)); }
  if (HW[1] > 0.02) { a = HW[1] * (0.3 + 0.7 * su) * (1 - 0.6 * P.ms); glow(SUNX, 45, 38, CUR[2], 0.55 * a); glow(SUNX, 44, 21, [255, 236, 180], 0.75 * a * su); y = 42 - 60 * smooth01(HW[0], 0, 1) + 16 * smooth01(HW[2], 0, 0.7); a = su * Math.min(1, HW[1] * 8); if (a > 0.03) ell(SUNX, y, 5.4, 5.4, '#fff8d4', a); }
  if (HW[2] > 0.02) { y = 21 + 34 * (1 - smooth01(HW[2], 0, 0.95)); a = su * smooth01(HW[2], 0.1, 0.6) * (1 - P.th); if (a > 0.03) { glow(MOONX, y, 16, [190, 214, 255], 0.5 * a); ell(MOONX, y, 4, 4, '#f8f8ec', a); dot(MOONX - 1.5, y - 1, [206, 214, 226], a); dot(MOONX + 1, y + 1, [212, 220, 232], a); dot(MOONX - 0.5, y + 1.5, [212, 220, 232], a); } }
}
function art(R) { var o = []; R.forEach(function (r, y) { r.split(' ').forEach(function (q) { var a = q.split(/[:*]/).map(Number), i; for (i = 0; i < a[2]; i++) o.push(a[0] + i, y, a[1]); }); }); return new Float32Array(o); }
/* fair weather: flat feet, stepped tops */
var CU1 = art(['9:4*4', '7:4*7 14:3*2', '6:4*8 14:3*3 20:4*3', '3:4*4 7:4*5 12:3*4 18:4*5 23:3*2', '2:4*6 8:3*5 13:4*5 18:3*4 22:4*3 25:3*4', '0:4*5 5:3*5 10:4*3 13:3*6 19:3*5 24:2*6', '0:3*6 6:2*5 11:3*5 16:2*8 24:2*7', '2:2*8 10:1*9 19:1*11']);
var CU2 = art(['5:4*3', '4:4*5 9:3*1 12:4*2', '1:4*4 5:3*4 9:4*4 13:3*3', '0:3*5 5:2*5 10:3*4 14:2*4', '2:1*14']);
function showCloud(A, X, Y, a, cs) { var i, x, c; X = Math.round(X); for (i = 0; i < A.length; i += 3) { x = X + A[i]; if (x < 0 || x >= W) continue; c = A[i + 2] * 3; bl(((Y + A[i + 1]) * W + x) * 3, cs[c], cs[c + 1], cs[c + 2], a); } }
var CS = new Float64Array(18);
function cumuli(s) { var i, j, a = smooth01(s.L.cu, 0, 1); for (i = 0; i < 5; i++) for (j = 0; j < 3; j++) CS[i * 3 + j] = CUR[7][j] + (CUR[6][j] - CUR[7][j]) * (i < 1 ? 0 : (i - 0.6) / 3.4); function m(v) { v %= 176; return v < 0 ? v + 176 : v; } showCloud(CU1, m(s.dr * 1.1 + 6) - 34, 20, a, CS); showCloud(CU2, m(s.dr * 1.1 + 96) - 34, 11, a, CS); showCloud(CU1, m(s.dr * 1.1 + 128) - 34, 12, a, CS); }
function overcast2(s) {
  var P = s.L, w = s.w, y, x, i, v, f, a, d = Math.floor(s.dr), oc = Math.min(1, P.oc), c0 = CUR[7], c1 = CUR[6], q = 20 * w[5] + 40 * w[8] + 9 * w[9] + 52 * w[6] + 31 * w[7], th, dp = 25 + 12 * w[6] + 6 * w[5] - 8 * w[7] - 3 * w[3];
  for (y = 0; y < 44; y++) { th = y * 0.9 + q; for (x = 0; x < W; x++) { i = y * W + x; if (MT[i]) continue; v = cdn(x - d + q * 5, th); a = clamp((dp + (CD[v] - 0.5) * 38 - y) / 9 + (w[3] + w[8]) * 0.3, 0, 1) * oc; if (a < 0.02) continue; f = Math.floor(CL9[v] * 6.99) / 6; i *= 3; a *= 0.92; bl(i, c0[0] + (c1[0] - c0[0]) * f, c0[1] + (c1[1] - c0[1]) * f, c0[2] + (c1[2] - c0[2]) * f, a); } }
}
function wisps(s) { var y, x, v, a = s.L.wi, d = s.dr * 1.4, c = CUR[6], c2 = CUR[7]; for (y = 4; y < 30; y++) for (x = 0; x < W; x++) { v = nz(x * 0.7 - d + y * 2.2, y * 2.6 + 14) - 0.69 + (a - 1) * 0.3 - Math.abs(y - 15) * 0.008; if (v > 0) bl((y * W + x) * 3, v > 0.05 ? c[0] : (c[0] + c2[0]) / 2, v > 0.05 ? c[1] : (c[1] + c2[1]) / 2, v > 0.05 ? c[2] : (c[2] + c2[2]) / 2, Math.min(0.72, v * 12)); } }
/* storm: one heavy mass leaning in from the right, a low ragged slit of light over the sea at the left */
function stormMass(s) { var x, y, v, a, f, d = s.dr * 0.7, m = s.L.ms, c0 = CUR[7], c1 = CUR[6]; for (x = 0; x < W; x++) { f = 30 + 17 * smooth01(x, 40, 84) - 3 * smooth01(x, 10, 34) + (nz(x * 1.3 - d, 20) - 0.5) * 7 - (1 - m) * 60; for (y = 0; y < Math.min(46, f + 9); y++) { if (MT[y * W + x]) continue; v = clamp((f - y + (CD[cdn(x - Math.floor(d), y + 20)] - 0.5) * 24) / 3, 0, 1); if (v < 0.02) continue; a = clamp(CL9[cdn(x - Math.floor(d), y + 20)] * 0.95 - 0.08 + (v < 0.9 ? 0.2 : 0), 0, 1); a = Math.floor(a * 6.99) / 6; bl((y * W + x) * 3, c0[0] + (c1[0] - c0[0]) * a, c0[1] + (c1[1] - c0[1]) * a, c0[2] + (c1[2] - c0[2]) * a, v * 0.96); } } }
var BOWC = [[255, 104, 104], [255, 176, 84], [255, 236, 116], [116, 224, 132], [100, 188, 255], [164, 132, 240]];
function rainbow(s) { var b = s.bow, a = b < 0 ? 0 : smooth01(b, 7, 14) * (1 - smooth01(b, 84, 95)) * 0.6 * HW[0], x, y, d; if (a < 0.01) return; for (y = 0; y < 46; y++) for (x = 30; x < W; x++) { if (MT[y * W + x]) continue; d = 47 - Math.sqrt((x - 78) * (x - 78) + (y - 52) * (y - 52)); if (d < 0 || d >= 6) continue; bl((y * W + x) * 3, BOWC[d | 0][0], BOWC[d | 0][1], BOWC[d | 0][2], a); } }

/* ---- the castle in its light ---- */
function shade(s) {
  var P = s.L, x, y, p, i, l, w, n, m, r, g, b, h0 = HW[0] + HW[2] * 0.86, h1 = HW[1], flat = clamp(P.oc * 0.62 - P.wt * 0.42 + P.ms * 0.5 + P.fg * 0.4 - P.th, 0, 0.72), sn = P.sn, ic = P.ic, pk = P.pk, gu = P.gu, wt = P.wt, cu = P.cu, F = s.fa, d = s.dr * 1.5, rw = s.rw, yf = s.yf, k, cb, th, iq = clamp(sn * 1.1 - 0.25, 0, 0.85), hi = s.hi;
  for (y = 0; y < H; y++) for (x = CX0[y]; x <= CX1[y]; x++) { p = y * W + x; m = MT[p]; if (!m) continue; i = p * 3;
    if (m === 2) { cb = s.cg[WID[p]]; r = RD[0] * 0.72; g = RD[1] * 0.72; b = RD[2] * 0.8; if (iq > 0) { r += (RI[0] - r) * iq * 0.6; g += (RI[1] - g) * iq * 0.6; b += (RI[2] - b) * iq * 0.6; } if (cb > 0.01) { k = cb * (0.88 + 0.12 * Math.sin(s.t * 5 + WID[p] * 2.3) * Math.sin(s.t * 3.1 + WID[p])); r += (255 - r) * k; g += (214 - g) * k; b += (112 - b) * k; } fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; continue; }
    l = LA[p] * h0 + LR[p] * h1; if (flat > 0.01) l += (0.56 + (l - 0.56) * 0.5 - l) * flat; l += GR[p]; if (F > 0.02) l += F * 0.3 * (LR[p] > 0.5 ? 1 : 0.3);
    if (cu > 0.02) { k = nz(x * 0.62 - y * 0.5 - d * 0.62, 12 + y * 0.12); k = clamp((k - 0.5) * 7, 0, 1); l -= 0.3 * cu * k * (1 - h1 * 0.5); }
    w = FR[p] ? 0 : clamp((y - 46.5 + GR[p] * 14) * 0.14, 0, 0.85); if (FR[p]) l += 0.07 + 0.12 * h1; else l -= w * 0.1; if (wt > 0.01) w = Math.max(w, clamp(wt * 1.7 - 0.7 * UPN[p] + GR[p], 0, 1)); k = y + (UPN[p] - 0.6) * 5 | 0; k = rw[k < 0 ? 0 : k > 63 ? 63 : k]; l -= 0.15 * k; if (k > w) w = k; if (yf < 64) { k = y + (UPN[p] - 0.6) * 5 - yf; if (k > -0.5 && k < 1.8) l += 0.3; } if (pk > 0.02) l += PIT[p] * Math.min(1, pk) * (pk > hsh(p >> 2) * 0.9 ? 1 : 0); if (gu > 0.02 && GUL[p] < gu) { l -= 0.24; w = Math.min(1, w + 0.3); }
    if (m === 3) { r = INL[WID[p]]; k = clamp(0.45 + l * 0.6, 0.3, 1.1); fb[i] = Math.min(255, r[0] * k * PL[0]); fb[i + 1] = Math.min(255, r[1] * k * PL[1]); fb[i + 2] = Math.min(255, r[2] * k * PL[2]); continue; }
    n = l < 0 ? 0 : l > 1 ? RN - 1 : l * (RN - 1) | 0; n *= 3; th = UPT[p] + (UPT[p] > 0.25 ? (UPN[p] - 0.6) * 0.9 + 0.12 : GR[p]);
    if (sn > 0.01 && th < sn * 0.98) { fb[i] = RS[n]; fb[i + 1] = RS[n + 1]; fb[i + 2] = RS[n + 2]; continue; }
    r = RD[n] + (RWt[n] - RD[n]) * w; g = RD[n + 1] + (RWt[n + 1] - RD[n + 1]) * w; b = RD[n + 2] + (RWt[n + 2] - RD[n + 2]) * w;
    if (iq > 0) { r += (RI[n] - r) * iq; g += (RI[n + 1] - g) * iq; b += (RI[n + 2] - b) * iq; }
    if (ic > 0.05 && GR[p] * 9 + LA[p] * 0.5 > 1.02 - ic * 0.28) { k = 0.62 * ic; r += (RS[(RN - 1) * 3] - r) * k; g += (RS[(RN - 1) * 3 + 1] - g) * k; b += (RS[(RN - 1) * 3 + 2] - b) * k; }
    fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; }
}
/* candles: light on the sand round every lit window, jars on the road */
function candles(s) {
  var i, a, fl, dk = clamp(HW[2] + HW[1] * 0.62 + s.L.ms * 0.2 + s.L.fg * 0.2, 0, 1), x, y, p, X, Y, d, j, R, R2, q; for (i = 0; i < WN; i++) { a = s.cg[i]; if (a < 0.02 || !WU[i]) continue; fl = 0.86 + 0.14 * Math.sin(s.t * 4.3 + i * 1.7) * Math.sin(s.t * 2.7 + i); X = WX[i]; Y = WY[i]; R = i === 40 ? 15 : i === 2 ? 10 : 9; R2 = R * R; q = a * fl * 0.62 * dk;
    for (y = Math.max(0, Math.ceil(Y - R)); y <= Math.min(63, Y + R); y++) for (x = Math.max(0, Math.ceil(X - R)); x <= Math.min(127, X + R); x++) { p = y * W + x; if (MT[p] !== 1) continue; d = 1 - ((x + 0.5 - X) * (x + 0.5 - X) + (y - Y) * (y - Y) * 1.2) / R2; if (d <= 0) continue; d = d * d * 0.95 * q * (0.6 + 0.5 * LA[p]); j = p * 3; fb[j] += (255 - fb[j]) * d; fb[j + 1] += (164 - fb[j + 1]) * d; fb[j + 2] += (84 - fb[j + 2]) * d * 0.8; }
    if (i === 2 || i === 30) { dot(X, Y + 1, [255, 226, 140], a); dot(X, Y, [255, 244, 190], a * fl); if (i === 2) { dot(X - 3, Y + 1, [255, 214, 120], a); dot(X + 2, Y + 1, [255, 214, 120], a); } } if (i > 43) { dot(X, Y, [255, 232, 150], a); dot(X, Y - 1, [255, 206, 110], a * 0.6); } }
}
/* icicles hang under arches, bridge and ledges */
var ICI = [[26, 45, 3], [29, 44, 2], [33, 45, 4], [36, 44, 2], [40, 45, 3], [103, 31, 2], [106, 30, 3], [109, 31, 2], [71, 11, 2], [76, 11, 2], [93, 20, 2], [97, 20, 3], [101, 20, 2], [50, 50, 3], [52, 50, 2], [17, 40, 2], [23, 40, 3], [70, 40, 3], [84, 36, 2], [99, 35, 3], [66, 28, 2], [82, 27, 2], [91, 26, 3], [112, 36, 2], [115, 36, 3]];
function icicles(s) { var i, j, q, n, a = s.L.ic, c = [RS[(RN - 1) * 3], RS[(RN - 1) * 3 + 1], RS[(RN - 1) * 3 + 2]], c2 = [RI[60], RI[61], RI[62]], u, y; for (i = 0; i < ICI.length; i++) { q = ICI[i]; if (i < 5 && s.b[6] < 0.9 || i > 4 && i < 8 && s.b[4] < 0.9) continue; u = (s.t * 0.05 + hsh(i * 3.9)) % 1; n = Math.round((q[2] + 1) * a * (u < 0.86 ? 0.5 + u * 0.6 : 0.4)); for (j = 0; j < n; j++) dot(q[0], q[1] + j, j ? c : c2, 0.9); if (s.sc === 8 && u > 0.86 && u < 0.91) { y = q[1] + 3 + (u - 0.86) * 20 * 12; dot(q[0], y, c, 0.9); } } }

/* ---- sand, water and mirror on the beach ---- */

function beach(s) {
  var P = s.L, x, y, p, i, e, lev, d, r, g, b, n, l, sw = 0.05 + 0.05 * P.am, t = s.t, q, m, ym, a, k, ph, w, B = bore(s), sn = P.sn, wt = P.wt, cn = CUR[4], cf = CUR[3], cr = CUR[5], sl = CUR[2], am = P.am, dry, mu = P.mu, xs, front, j, gl, pc, pg, cu = P.cu, sk = CUR[1], hi, wat, sc = [CUR[13][0], CUR[13][1], CUR[13][2]], su = Math.max(HW[1], HW[2] * 0.9) * (0.15 + 0.85 * (s.sun || 0)), sx = HW[1] > HW[2] ? SUNX : MOONX;
  var base = P.td + sw * Math.sin(t * 0.7) + 0.02 * Math.sin(t * 1.9), mc = [CUR[10][0] * 0.62 + cn[0] * 0.38, CUR[10][1] * 0.62 + cn[1] * 0.38, CUR[10][2] * 0.62 + cn[2] * 0.38]; s.lv = base; front = s.su < SWE ? front9(s) : 300;
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { p = y * W + x; if (MT[p]) continue; i = p * 3; e = GE[p]; lev = base + 0.035 * Math.sin(x * 0.21 + t * 0.8 + y) * am; if (x > 24 && B > 0.01) lev += B * 0.26 * (x < front ? 1 : 0); else lev += B * 0.1; if (x > 44 && y > 53) lev += mu * 0.42; d = lev - e; if (y < 49 && x < 46) d = Math.max(d, 0.3);
    wat = d > 0; 
    /* sand colour first */
    l = 0.72 + GR[p] * 1.1 + (nz(x * 1.6, y * 6) - 0.5) * (x > 52 ? 0.24 : 0.12) - 0.16 * HW[1]; if (cu > 0.02) { k = clamp((nz(x * 0.62 - y * 0.5 - s.dr * 0.93, 12 + y * 0.12) - 0.5) * 7, 0, 1); l -= 0.3 * cu * k; } if (P.pk > 0.05 && e > 0.9) l += PIT[p] * P.pk; w = clamp(1 + d * 2.6, 0, 1); if (y > 57 && x > 50) w *= 0.8; q = clamp(P.mi + 0.6 * HW[2] * (1 - sn), 0, 1); if (q > 0.02) w = Math.max(w, clamp(q * 1.5 - 0.75 * nz(x * 1.7 + 30, y * 5) + 0.05, 0, 0.95)); w = Math.max(w, wt * clamp(1.5 - UPN[p] * 0.7, 0, 1)); l = clamp(l, 0, 1); n = (l * (RN - 1) | 0) * 3;
    if (sn > 0.02 && !wat && w - wt * 0.6 < 0.8 && UPN[p] * 0.75 < sn) { r = RS[n]; g = RS[n + 1]; b = RS[n + 2]; w = 0; } else { r = RD[n] + (RWt[n] - RD[n]) * w; g = RD[n + 1] + (RWt[n + 1] - RD[n + 1]) * w; b = RD[n + 2] + (RWt[n + 2] - RD[n + 2]) * w; if (sn > 0.3 && !wat) { k = 0.4 * sn; r += (RI[n] - r) * k; g += (RI[n + 1] - g) * k; b += (RI[n + 2] - b) * k; } }
    gl = wat ? 0.5 + 0.16 * (1 - Math.min(1, am * 1.6)) : w > 0.4 ? (w - 0.4) * 0.95 : 0;
    if (wat) { q = clamp((y - 46) / 12, 0, 1); a = clamp(0.55 + d * 2.6, 0, 0.95); r += (cf[0] + (cn[0] - cf[0]) * q - r) * a; g += (cf[1] + (cn[1] - cf[1]) * q - g) * a; b += (cf[2] + (cn[2] - cf[2]) * q - b) * a; if (mu > 0.02 && x > 20) { a = mu * 0.7 * Math.min(1, (x - 20) / 30); r += (mc[0] - r) * a; g += (mc[1] - g) * a; b += (mc[2] - b) * a; } }
    if (gl > 0.02) { /* mirror: sky above the sea, castle beside the moat */
      if (y > 53) { ym = x < 44 ? 53 - (y - 54) * 1.7 : 56 - (y - 57) * 2.4; ym = ym < 1 ? 1 : ym | 0; xs = x + (wat ? Math.round((nz(x * 4 + t * 9, y * 11) - 0.5) * 3.4) : 0); xs = xs < 0 ? 0 : xs > 127 ? 127 : xs; j = (ym * W + xs) * 3; r += (fb[j] - r) * gl; g += (fb[j + 1] - g) * gl; b += (fb[j + 2] - b) * gl; } else { r += (sl[0] - r) * gl * 0.7; g += (sl[1] - g) * gl * 0.7; b += (sl[2] - b) * gl * 0.7; } }
    if (wat) { /* swell and foam */
      ph = Math.pow(y - 45, 0.72) * 2.5 - s.wv * 2 + nz(x * 1.4, y * 2 + 9) * 2.4; q = Math.sin(ph); if (x < 50 && am > 0.05) { if (q > 0.72 && d > 0.05) { a = Math.min(0.8, (q - 0.72) * 3.4) * Math.min(1, am * 1.2) * (y < 50 ? 0.6 : 1); if (nz(x * 3 + t * 2, y * 7) > 0.62 - 0.3 * am) { r += (cr[0] - r) * a; g += (cr[1] - g) * a; b += (cr[2] - b) * a; } } else if (q < 0 && q > -0.6) { a = 0.18 * Math.min(1, am); r += (cf[0] - r) * a; g += (cf[1] - g) * a; b += (cf[2] - b) * a; } }
      if (d < 0.05 + 0.03 * am && nz(x * 5 + t * 1.3, y * 13) > 0.36) { a = 0.72 * clamp(am * 1.5 + B, 0.2, 1); r += (cr[0] - r) * a; g += (cr[1] - g) * a; b += (cr[2] - b) * a; } 
      if (mu > 0.3 && x > 44 && y > 53) { k = nz(x * 5 - t * 20, y * 19); if (k > 0.66) { a = 0.55 * mu; r += (cr[0] - r) * a; g += (cr[1] - g) * a; b += (cr[2] - b) * a; } } }
    if (su > 0.05 && (wat || w > 0.75) && x < 60) { a = Math.abs(x + 0.5 - sx) / (2.6 + (y - 46) * 0.5); if (a < 1 && nz(x * 4 + t * 5, y * 13) > 0.26 + a * 0.4) { a = su * (0.85 - a * 0.5) * (wat ? 1 : 0.55); r += (sc[0] - r) * a; g += (sc[1] - g) * a; b += (sc[2] - b) * a; } }
    fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; }
}
/* long shadows of the castle over the near bank at dusk: away from the sun */
function castShadow(s) { var a = HW[1] * (s.sun || 0) * 0.5, x, y, p, u; if (a < 0.02) return; var c = CUR[11]; for (y = 58; y < H; y++) for (x = 50; x < W; x++) { p = y * W + x; if (MT[p]) continue; u = (x - (y - 56) * 2.6) % 21; if (u < 0) u += 21; if (u < 12) bl(p * 3, c[0], c[1], c[2], a * Math.min(1, (12 - u) / 2, (u + 1) / 2)); else bl(p * 3, CUR[8][0], CUR[8][1], CUR[8][2], a * 0.35); } }
/* storm: breakers roll in from the left and burst over the outer walls */
var SFW = new Float64Array(W + 2);
function breaker(s, off, sc) {
  var P = s.L, v = s.t / 7.2 + off, u = v % 1, id = Math.floor(v) % 7, xp = 22 + 7 * hsh(id * 3.3 + off) + u * 9, yb = 47 + 13 * Math.pow(u, 1.2), h = 25 * sc * smooth01(u, 0.05, 0.58) * (1 - smooth01(u, 0.62, 0.9)) * P.bw, br = smooth01(u, 0.5, 0.78), x, y, top, i, k, q, hx, n, fo, a = 1 - smooth01(u, 0.88, 1), cd = CUR[3], cn = CUR[4], cr = CUR[5], sh = Math.floor(u * 30); if (P.bw < 0.05) return;
  var g0 = mx(cn, cr, 0.3), g1 = [cn[0] * 0.86, cn[1] * 1.04, cn[2] * 0.96], g2 = mx(g1, cd, 0.6), g3 = [cd[0] * 0.84, cd[1] * 0.92, cd[2] * 0.9], GG = [g0, g1, g1, g2, g3], z;
  for (x = 0; x < 58; x++) { k = (x - xp - 5) / (x > xp + 5 ? 8.4 : 24); hx = h * (0.42 + 0.58 * Math.exp(-k * k)) * (1 - smooth01(x, 40, 60)) + (nz(x * 2.6 - sh, 7 + id) - 0.5) * 3 * Math.min(1, h / 8); hx = Math.max(0, hx); if (hx < 0.8) continue; top = Math.round(yb - hx); n = Math.round(yb + 1.5 + 2.5 * br);
    /* closed crest of foam, below it the smooth green front */
    fo = Math.min(hx, 2 + hx * 0.08) + br * (hx + 5) + (nz(x * 3 + sh, 30) - 0.5) * 3 * Math.min(1, h / 8); fo = Math.max(2, fo);
    for (y = top; y < n; y++) { i = y * W + x; if (y < 0 || y > 63 || MT[i] && (x > 42 || y < 50 && x > 38)) continue; i *= 3; q = y - top; if (q < fo) { q = q < 2 ? 0 : clamp((0.62 - CL9[cdn(x * 1.6 - u * 40 + id * 30, y * 1.5 + u * 14)]) * 1.9 + q / (hx + 6) * 0.35, 0, 1); q = Math.floor(q * 3.99) / 3 * 0.62; bl(i, cr[0] + (cn[0] - cr[0]) * q, cr[1] + (cn[1] - cr[1]) * q, cr[2] + (cn[2] - cr[2]) * q, 0.96 * a); continue; }
      z = GG[Math.floor(clamp((q - fo) / Math.max(3, n - top - fo) * 1.05, 0, 0.99) * 5)]; bl(i, z[0], z[1], z[2], 0.96 * a); if (nz(x * 3 + y * 3 - sh, y + id * 9) > 0.66) bl(i, g0[0], g0[1], g0[2], 0.45 * a); }
    if (hx > 6 && hsh(x * 3.1 + id) > 0.55) { k = (2 + 4 * hsh(x * 7.7 + id)) * Math.min(1, h / 14); for (y = 1; y < k; y++) dot(x + y * 1.4, top - y, cr, 0.8 * (1 - y / 7) * a); } }
  if (s.b[5] > 0.3) splashFan(s, 21, 49, (u - 0.5) * 7.2, 20 * sc * P.bw, 3 + id * 5); splashFan(s, 44, 50, (u - 0.6) * 7.2, 31 * sc * P.bw, 5 + id * 5);
}
function splashFan(s, x0, y0, v, h, sd) {
  if (v < 0 || v > 1.7) return; var i, j, q, n, r, x, y, cr = CUR[5], cn = mx(CUR[4], CUR[5], 0.55), g = Math.sin(Math.min(1, v / 1.5) * PI), a = 1 - smooth01(v, 0.95, 1.7); for (i = 0; i < 17; i++) { q = (i - 8) / 8; n = h * (0.45 + 0.7 * hsh(i * 3.7 + sd)) * (1 - 0.45 * Math.abs(q)) * g; for (j = 0; j < n; j++) { r = j / n; x = x0 + q * (3 + j * 0.62) + v * 3; y = y0 - j + v * v * 3 + r * 0; if (r > 0.62 && hsh(i * 9 + j + sd) < (r - 0.5) * 1.4) continue; dot(x, y, r < 0.3 && hsh(i + j * 3) < 0.4 ? cn : cr, a * (1 - r * 0.3)); if (r < 0.5 && h > 8.5) dot(x + 1, y, cr, a * 0.9); } }
}

/* ---- small things that never stop: trickling sand, spindrift, runnels, sliding snow ---- */
var TRK = [[68, 28, 9], [90, 26, 8], [104, 36, 9], [73, 40, 9], [60, 42, 8], [96, 46, 8], [84, 21, 6]];
function trickles(s) { var P = s.L, a = clamp(1 - P.wt * 1.4 - P.sn * 1.5, 0, 1), i, j, q, u, y, x, c = CUR[8], c2 = CUR[9]; if (a < 0.05) return; for (i = 0; i < TRK.length; i++) { q = TRK[i]; u = (s.t + i * 5.3) % 17; if (u > 6.5) continue; for (j = 0; j < 14; j++) { y = (s.t * 9 + j * q[2] / 14 * 1.7 + hsh(j) * 2) % q[2]; if (u < 1 && y > u * q[2] || u > 5.4 && y < (u - 5.4) * q[2]) continue; x = q[0] + (hsh(j * 3.3) < 0.5 ? 0 : 1) * (y > q[2] * 0.5 ? 1 : 0); dot(x, q[1] + 1 + y, j & 1 ? c : c2, 0.62 * a); }  } }
var CRS = [[74, 1, 1], [80, 7, 1], [98, 11, 1.2], [58, 17, 1], [114, 24, 0.9], [88, 20, 1], [101, 26, 1.1], [64, 30, 0.8], [112, 34, 1], [94, 47, 0.9], [124, 40, 1], [20, 33, 0.8], [40, 39, 0.7], [54, 41, 0.8]];
function spindrift(s) {
  var a = smooth01(s.L.wn, 0.3, 1) * (1 - 0.75 * s.L.wt), i, j, q, n, x, y, g, u, c = CUR[8], c2 = CUR[9], v; if (a < 0.03) return;
  for (i = 0; i < CRS.length; i++) { q = CRS[i]; g = 0.35 + 0.65 * smooth01(Math.sin(s.t * 1.1 - q[0] * 0.05 + 0.6), -0.4, 0.8); n = 26 * g; for (j = 0; j < 34; j++) { u = (s.t * (1.0 + 0.3 * hsh(j * 1.7)) + hsh(j * 5.1 + i)) % 1; v = u * n; x = q[0] + v * 1.15 + s.lean; y = q[1] - 1 + v * 0.12 + (hsh(j * 7.3 + i) - 0.45) * v * 0.32 + Math.sin(v * 0.35 - s.t * 5) * 0.7; dot(x, y, j % 3 ? c : c2, a * (1 - u) * 0.8 * q[2]); if (u < 0.5) dot(x + 1, y, c, a * (1 - u) * 0.5); } }
  /* sand hissing low over the bank */
  for (j = 0; j < 46; j++) { u = (s.t * (0.9 + 0.4 * hsh(j)) + hsh(j * 3.7)) % 1; x = 46 + u * 86; y = 58 + hsh(j * 9.1) * 6 - Math.sin(u * 20 + j) * 0.5; dot(x, y, c, 0.55 * a); dot(x - 1, y, c, 0.4 * a); }
}
var RUN = [[62, 31, 9], [71, 29, 10], [86, 26, 9], [97, 25, 8], [56, 43, 8], [68, 41, 10], [80, 38, 12], [92, 36, 11], [106, 35, 10], [74, 50, 6], [90, 47, 8], [104, 46, 9], [118, 45, 9], [70, 20, 6], [82, 20, 7]];
function runnels(s) { var a = clamp(s.L.ra * 1.2, 0, 1) * s.L.wt, i, j, q, n, y, x, m = s.L.mu, c = mx(CUR[5], CUR[9], 0.35), k; if (a < 0.05) return; for (i = 0; i < RUN.length; i++) { q = RUN[i]; if (m < 0.3 && i % 3 === 1) continue; n = q[2]; if (Math.abs(q[0] - GX) < 17 && q[1] > 34) continue; for (j = 0; j < n; j++) { y = q[1] + j; x = q[0] + Math.round(Math.sin(j * 0.7 + i) * 0.9); k = nz(i * 40 + j * 6 - s.t * (40 + 14 * m), i * 11); if (k > 0.52 - 0.12 * m) { dot(x, y, c, a * (0.5 + 0.45 * m)); if (m > 0.4 && k > 0.5) dot(x + 1, y, c, 0.4 * m); } } } }

/* sand slides down a tower that is going */
var SLD = [[74, 2, 20], [97, 13, 24], [58, 17, 24], [113, 24, 24], [106, 28, 8], [20, 33, 21], [34, 40, 13], [48, 44, 12]];
function slides(s) { var i, j, q, T, v, y, x, u, c = CUR[9], c2 = CUR[11], n; for (i = 0; i < 9; i++) { if (i < 8) { T = STAND[s.sc][i]; if (!(T < s.b[i] - 0.005 && s.ch > FALLAT[i])) continue; q = SLD[i]; } else { if (!s.sl) continue; q = [EX, EY - 16, 16]; } v = i < 8 ? s.b[i] : s.e / 3; for (j = 0; j < 22; j++) { u = (s.t * (1.1 + 0.4 * hsh(j)) + hsh(j * 4.7)) % 1; y = q[1] + q[2] * (1 - v) + u * u * q[2] * v; x = q[0] + (hsh(j * 2.9 + i) - 0.5) * (5 + 9 * u); dot(x, y, j & 1 ? c : c2, 0.9); if (j % 3 === 0) dot(x + 1, y, c, 0.8); } } }

/* ---- air ---- */
function fogVeil(s) {
  var a = s.L.fg, x, y, p, v, c = mx(CUR[2], CUR[1], 0.25), c0 = mx(CUR[0], CUR[1], 0.15), c1, d = s.t * 1.2, dd = Math.floor(s.t * 1.2), br = 0.5 + 0.5 * Math.sin(s.t * 0.26), e, h; if (a < 0.02) return; for (y = 0; y < H; y++) { c1 = mx(c0, c, smooth01(y, 2, 34)); if (y > 46) c1 = mx(c1, CUR[4], 0.35 * smooth01(y, 46, 58)); for (x = 0; x < W; x++) { p = y * W + x; h = y + (nz(x * 0.9 - d, 20 + y * 0.6) - 0.5) * 17; if (a < 0.4) v = a * (0.35 + 0.5 * smooth01(h, 14, 44)); else { v = 0.05 + 0.91 * smooth01(h, 13 + 7 * br, 25 + 9 * br); if (y > 49) v *= 1 - 0.62 * smooth01(y, 49, 59) * smooth01(x, 30, 62); if (!MT[p] && y < 46) v = Math.max(v, 0.62); v *= smooth01(a, 0.2, 1); } h = MT[p] ? 0.8 + 0.12 * nz(x * 1.1 - d * 2.2, y * 1.6) : 0.96; if (v > h) v = h; h = CL9[cdn(x - dd, y * 0.8 + 11)] - 0.5; h = Math.floor(h * 8) * 2.4; bl(p * 3, c1[0] + h, c1[1] + h, c1[2] + h, v); } }
}
function rainFall(s) {
  var a = s.L.ra, n = Math.round(150 * a), i, j, x, y, l, sl = 0.1 + 0.55 * s.L.wn + 0.12 * (1 - Math.min(1, a)), c = mx(CUR[5], [255, 255, 255], 0.25), hv = smooth01(a, 0.5, 1), u; if (n < 1) return;
  for (i = 0; i < n; i++) { l = 3 + Math.round(4 * hv * hsh(i)) + (i % 3); u = (s.rp * (0.9 + 0.35 * hsh(i * 3.1)) + hsh(i * 7.7) * 90) % 84; y = u - 10; x = (hsh(i * 5.3 + Math.floor((s.rp * (0.9 + 0.35 * hsh(i * 3.1)) + hsh(i * 7.7) * 90) / 84)) * 150 - 20) + y * sl; for (j = 0; j < l; j++) dot(x - j * sl, y - j, c, (0.2 + 0.25 * hsh(i * 2.1)) * (1 + 0.35 * hv)); }
  for (i = 0; i < 26 * a; i++) { u = (s.t * 2.2 + hsh(i * 3.3)) % 1; j = Math.floor(s.t * 2.2 + hsh(i * 3.3)); x = hsh(i * 9.7 + j * 1.3) * 128; y = 50 + hsh(i * 4.1 + j * 2.7) * 13; if (u < 0.5) { dot(x - 1 - u * 2, y - 1 - u * 2, c, 0.7 * (1 - u)); dot(x + 1 + u * 2, y - 1 - u * 2, c, 0.7 * (1 - u)); } }
}
var LED = [[66, 41], [72, 20], [80, 19], [90, 24], [97, 11], [104, 34], [60, 41], [76, 36], [88, 33], [70, 49], [84, 46], [100, 45], [112, 43], [122, 44], [56, 61], [68, 62], [84, 61], [104, 62], [116, 63], [36, 39], [20, 32], [48, 41]];
function hailFall(s) { var a = s.L.hl, i, u, x, y, j, q, c = mx(CUR[5], [255, 255, 255], 0.7), v; if (a < 0.02) return; for (i = 0; i < 60 * a; i++) { v = s.t * (0.9 + 0.3 * hsh(i * 3.1)) + hsh(i * 7.7); u = v % 1; j = Math.floor(v); q = LED[Math.floor(hsh(i * 4.4 + j * 3.3) * LED.length)]; x = q[0] + (hsh(i * 2.2 + j) - 0.5) * 9; if (u < 0.5) { y = q[1] - (0.5 - u) * 130; dot(x - (0.5 - u) * 12, y, c); dot(x - (0.5 - u) * 12, y - 1, c, 0.45); } else { v = (u - 0.5) * 2; y = q[1] - 1 - Math.sin(v * PI) * (4 + 4 * hsh(i)); x += v * (hsh(i * 5 + j) - 0.3) * 13; dot(x, y, c); } } }
function hailLie(s) { var a = clamp(s.L.pk, 0, 1) * clamp(s.L.hl * 1.4 + (s.sc === 7 ? 0.3 : 0), 0, 1), i, x, y, c = mx(CUR[5], [255, 255, 255], 0.6); if (a < 0.03) return; for (i = 0; i < 70; i++) if (hsh(i * 6.1) < a) { x = 52 + hsh(i * 3.9) * 75; y = 58.5 + hsh(i * 8.3) * 5.4; if (MT[Math.floor(y) * W + Math.floor(x)]) continue; dot(x, y, c, 0.95); } }
function flakes(s) { var P = s.L, n = Math.round(80 * P.fk + 60 * P.sl), i, x, y, v, c = [255, 255, 255], sp; if (n < 1) return; c = mx(CUR[13], c, 0.55); for (i = 0; i < n; i++) { sp = P.sl > P.fk && i % 2 ? 4.5 : 1; v = s.fp * (0.7 + 0.5 * hsh(i * 3.7)) * sp + hsh(i * 7.1) * 70; y = v % 70 - 3; x = (hsh(i * 5.9 + Math.floor(v / 70)) * 140 + (sp > 1 ? y * 0.35 : Math.sin(s.t * 0.7 + i) * 2.4 + y * 0.2 * P.wn)) % 134 - 3; dot(x, y, c, sp > 1 ? 0.6 : 0.95); if (i % 4 === 0) dot(x + (sp > 1 ? 0 : 1), y + (sp > 1 ? -1 : 0), c, 0.7); } }
/* a gull far out, beats and glides */
function gull(s) { var a = clamp(1 - s.L.oc * 0.4 - s.L.ra * 3 - s.L.fg * 2 - s.L.ms * 2 - s.L.sn * 2 - HW[2] * 2, 0, 1), u, x, y, w, c; if (a < 0.3) return; u = (s.t * 3.2) % 190; x = -8 + u; if (x > 56) return; y = 31 - 5 * Math.sin(u * 0.05); w = Math.sin(s.t * 5) * 0.9 + 0.3; c = tint('#ffffff'); dot(x, y, c, a); y -= w > 0 ? 1 : 0; dot(x - 1, y, c, a); dot(x + 1, y, c, a); y -= w > 0.5 ? 1 : w < -0.2 ? -1 : 0; dot(x - 2, y, c, a); dot(x + 2, y, c, a); }

/* ---- the sea at work: every calm swell runs in through the viaduct, along the moat and up the sand; damp climbs the castle with it, and when the water drains one more layer stands, dark first, then drying to gold ---- */
var SWE = 8.4, STEP = [0.2, 0.26, 0.26, 0.26, 0.55, 0.3, 0.32, 0.26];
function need(s, i) { var d = STAND[s.sc][i] - s.b[i]; return d > 0.002 ? d : 0; }
function repairing(s) { for (var i = 0; i < 8; i++) if (need(s, i)) return true; return false; }
function sea(s, dt) {
  var i, y, v, rep, calm = s.sc !== 6 && s.sc !== 11, wild = s.sc > 6 && s.sc < 10; if (s.su < SWE) s.su += dt * s.sr; else s.gap += dt;
  if (s.su >= SWE && s.sc === 11 && s.gap > 0.4) { s.su = 1e-9; s.gap = 1e-9; s.sr = 1.5; s.top = 38; s.wsh = s.pp ? 1 : s.L.bw > 0.2 ? 2 : 0; s.te = 0; for (i = 0; i < 8; i++) s.tb[i] = 0; for (i = 0; i < 3; i++) s.tp[i] = 0; }
  if (s.su >= SWE && calm && s.gap > (repairing(s) ? 0.1 : 3.4) && s.ch > 3.2) { /* a new swell: what will it leave behind? */
    rep = repairing(s); s.su = 1e-9; s.gap = 1e-9; s.sr = rep ? 1.6 : 1.02; s.wsh = s.pp ? 2 : 0; s.top = rep ? -5 : 49; for (i = 0; i < 8; i++) s.tb[i] = i === 4 && (need(s, 3) > 0.01 || need(s, 1) > 0.01) ? s.b[4] : Math.min(Math.max(s.b[i], STAND[s.sc][i]), s.b[i] + STEP[i]);
    s.te = s.e > 2.9 ? (wild || rep || !s.held ? 3 : 0) : Math.min(3, Math.floor(s.e + 0.02) + 1); s.held = s.e > 2.9 ? 1 : 0; for (i = 0; i < 3; i++) s.tp[i] = Math.min(PTOP[i], s.pn[i] + 0.16); }
  /* spade and pail change only while the big wave stands over them */
  if (s.wsh === 2 && s.su < 3 && front9(s) >= 74) { if (s.sc === 11) s.pp = 1; else if (calm) s.pp = 0; s.wsh = 3; }
  /* the damp climbs, row by row, and dries again from the top */
  if (s.su < SWE && s.su > 0.7) { s.yf = 58 - (58 - s.top) * smooth01(s.su, 0.7, 3.7); if (s.su < 3.8) for (y = Math.max(0, Math.ceil(s.yf)); y < 64; y++) s.rw[y] = Math.min(0.95, s.rw[y] + dt * 6); } else s.yf = 70 + 1e-9;
  for (y = 0; y < 64; y++) s.rw[y] = Math.max(1e-9, s.rw[y] - dt * (y > 52 ? 0.04 : 0.085));
  /* the layers stand when it drains */
  if (calm && s.su > 3.5 && s.su < SWE) { for (i = 0; i < 8; i++) if (s.tb[i] > s.b[i]) s.b[i] = Math.min(s.tb[i], s.b[i] + dt * STEP[i] * s.sr / 2.6); if (s.te > s.e && !s.sl) { s.e = Math.min(s.te, s.e + dt * 0.55 * s.sr); if (s.e >= s.te - 1e-6) s.e = s.te + 1e-9; } for (i = 0; i < 3; i++) if (s.tp[i] > s.pn[i]) s.pn[i] = Math.min(s.tp[i], s.pn[i] + dt * 0.06 * s.sr); }
  if (s.su < SWE && s.su > 3.2 && s.te === 0 && s.e > 0.1) s.sl = 1; if (!calm && s.e > 0.02 && s.ch > 6) s.sl = 1;
  if (s.sl) { s.e = Math.max(0, s.e - dt * 1.05); s.eq = Math.min(1, s.eq + dt * 0.42); if (s.e <= 0.02) { s.e = 1e-9; s.sl = 0; } } else if (s.eq > (calm ? 0 : 0.5)) s.eq = Math.max(calm ? 1e-9 : 0.5, s.eq - dt * (s.e > 0.9 ? 0.12 : 0.03));
  v = s.sc === 6 || s.sc === 11 ? 0.45 : 1.001; for (i = 0; i < 3; i++) if (s.pn[i] > v) s.pn[i] = Math.max(v, s.pn[i] - dt * 0.06);
}
var PTOP = [0.74, 1, 0.84];
function front9(s) { return 14 + s.su * 31; }
function bore(s) { var u = s.su; return u > 7.8 ? 0 : smooth01(u, 0, 1.4) * (1 - smooth01(u, 4.2, 7.8)); }
/* the swell itself: pointed lip, steep dark face, a long back running off in foam */
function swell(s) {
  if (s.su > 4.2) return; var F = front9(s), amp = smooth01(s.su, 0.1, 0.8) * (1 - smooth01(F, 92, 116)) * (0.75 + 0.45 * s.L.am), x, y, k, h, top, yb, i, q, cr = CUR[5], cn = CUR[4], cf = mx(CUR[3], CUR[4], 0.4), cm = mx(CUR[4], CUR[5], 0.25), c, a; if (amp < 0.05) return;
  for (x = Math.max(4, Math.floor(F - 23)); x <= F + 1 && x < W; x++) { k = F - x; h = 4.6 * amp * (k < 1.6 ? (k + 1.2) / 2.8 : Math.exp(-(k - 1.6) / 8)) + (nz(x * 5 - s.t * 3, 12) - 0.5) * 1.1; if (h < 0.7) continue; yb = x < 44 ? 56 + (x - 14) * 0.05 : 58; top = Math.round(yb - h);
    for (y = top; y <= yb + 1; y++) { if (y > 63) break; i = (y * W + x) * 3; q = y - top; if (q === 0 || q < 2 && k < 7 && k > 0.6 || k > 7 && nz(x * 5 + y * 9, y * 13 + s.t) > 0.58) { c = cr; a = 0.95 - 0.03 * k; } else if (k < 1.7 || q > 2 && k < 4) { c = cf; a = 0.85; } else { c = q < 3 && k < 9 ? cm : cn; a = 0.85 * (1 - k / 24); } bl(i, c[0], c[1], c[2], a); } }
  splashFan(s, GX - 15, 56, (s.su - 1.5) * 1.05 / s.sr, 9 * amp, 3); splashFan(s, GX + 5, 56, (s.su - 2.1) * 1.05 / s.sr, 7 * amp, 8);
}
/* foam left hanging along the foot of the walls, and running back down the near sand */
function backwash(s) { var u = s.su, a, x, y, F = front9(s), c = CUR[5], q; if (u > 7.6 || u < 0.6) return; a = 1 - smooth01(u, 4.6, 7.6); for (x = 44; x < 126; x++) { if (x > F - 6) break; if (hsh(Math.floor(x / 3 + 0.6 * Math.sin(x)) * 2.7) < 0.4) continue; q = CL9[cdn(x * 3.7 - s.t * 1.5, 11)]; if (q > 0.52) dot(x, 57, c, 0.7 * a * Math.min(1, (q - 0.45) * 6)); if (q > 0.7) dot(x, 56, c, 0.6 * a * (1 - smooth01(u, 3.4, 5))); if (CL9[cdn(x * 3.1 + s.t * 2, 38)] > 0.6) dot(x, 58, c, 0.5 * a); } }

/* ---- what lies on the sand: a spade and a pail somebody left, shells, sea glass that winks ---- */
var TRE = [[66, 63, 0, 1], [90, 62, 1, 2], [96, 61, 2, 0], [100, 62, 4, 0], [103, 61, 3, 0], [119, 63, 0, 1], [93, 63, 2, 0], [105, 63, 0, 2], [112, 62, 2, 0], [114, 63, 4, 0]];
function treasures(s) {
  var i, q, c, r, sn = clamp(s.L.sn * 1.3, 0, 0.9), dn = 1 - 0.75 * s.L.mu, W3S = RSW(), g, h; for (i = 0; i < TRE.length; i++) { q = TRE[i]; r = INL[q[2]]; c = mx([Math.min(255, r[0] * PL[0]), Math.min(255, r[1] * PL[1]), Math.min(255, r[2] * PL[2])], W3S, sn);
    if (q[3] === 0) { dot(q[0], q[1], c, dn); dot(q[0] + 1, q[1], mx(c, CUR[10], 0.3), dn); g = Math.max(0, Math.sin(s.t * 0.9 + i * 2.1)); h = g * g * g * (1 - sn) * (0.4 + 0.6 * s.sun) * dn; if (h > 0.05) dot(q[0], q[1], CUR[13], h); }
    else { h = mx(c, CUR[10], 0.45); dot(q[0] - 1, q[1], c, dn); dot(q[0], q[1], h, dn); dot(q[0] + 1, q[1], c, dn); if (q[3] === 1) { dot(q[0] - 1, q[1] - 1, c, dn); dot(q[0], q[1] - 1, c, dn); dot(q[0] + 1, q[1] - 1, mx(c, CUR[10], 0.2), dn); } } }
}
/* thrown over by the storm: the pail on its side, rolled up by every wash and drawn back by it; the spade flat, half under the sand */
function washed(s) {
  var w = tint('#d09058'), ir = tint('#a8b4c8'), r = tint('#f0483c'), r2 = tint('#b82c38'), hi = tint('#ff9080'), dk = mx(r2, CUR[11], 0.55), u = s.su < SWE ? s.su : 0, q = smooth01(u, 1.95, 3) * (1 - smooth01(u, 3.6, 7.4)), X = Math.round(64.4 + 5 * q), Y = 63 - Math.round(q * 0.9), x, y, h, a = 0.8 + q * 7, m = Math.round(3 - 2.4 * Math.cos(a));
  for (x = 52; x < 63; x++) { dot(x, 63, CUR[10]); if (x > 52 && x < 62) dot(x, 62, CUR[x > 57 ? 8 : 9]); } for (x = 54; x < 59; x++) if (x !== 57) dot(x, 61, w); dot(53, 61, r); dot(53, 60, hi); dot(59, 61, ir); dot(60, 61, ir); dot(59, 60, mx(ir, [255, 255, 255], 0.45)); dot(61, 61, CUR[8]);
  for (x = 0; x < 7; x++) { h = x < 2 ? 4 : x < 4 ? 5 : 6; for (y = 0; y < h; y++) if (x < 6 || y > 0 && y < 5) dot(X + x, Y - y - (x < 2 ? 1 : 0), x === 6 ? hi : x === 5 ? (y === 0 || y === 5 ? hi : dk) : y > h - 2 ? hi : y < 2 ? r2 : r); }
  if (Math.sin(a) > -0.2) for (x = 2; x < 5; x++) dot(X + x, Y - clamp(m, 0, 4), ir);
  for (x = -1; x < 8; x++) if (CL9[cdn(x * 5 + s.t * 9, 23)] > 0.5) dot(X + x, 63, CUR[5], 0.7);
}
/* the wash over the near sand: ankle high in the storm, or one tall wave that buries spade and pail for a moment */
function wash(s) {
  if (!s.wsh || s.su > 4) return; var F = front9(s), tall = s.wsh > 1, H9 = (tall ? 17 : 5.5) * smooth01(F, 34, 62) * (1 - smooth01(F, 82, 116)), x, y, k, h, top, q, v, cr = CUR[5], cn = CUR[4], cf = mx(CUR[3], CUR[4], 0.35), cm = mx(CUR[4], CUR[5], 0.35), c; if (H9 < 0.7) return;
  for (x = Math.max(30, Math.floor(F - 46)); x <= F + 1 && x < W; x++) { k = F - x; h = H9 * (k < 7 ? Math.pow((k + 1) / 8, 0.62) : k < 21 ? 1 - (k - 7) * 0.018 : 0.748 * Math.exp(-(k - 21) / 9)) * smooth01(x, 26, 50) + (nz(x * 5 - s.t * 5, 33) - 0.2) * 2.6 * Math.min(1, H9 / 6); if (h < 1) continue; top = Math.round(64 - h);
    for (y = top; y < 64; y++) { q = y - top; v = CL9[cdn(x * 1.7 - F * 1.2, y * 2 + 5)]; v += (0.5 - q / h) * 0.22 + (k > 14 ? 0.1 : 0); c = q < 1 || q < 3 && v > 0.42 ? cr : q > 1 && k < 2 + q * 0.42 ? (v > 0.52 ? cn : cf) : v > 0.68 ? cr : v > 0.54 ? cm : v > 0.36 ? cn : cf; bl((y * W + x) * 3, c[0], c[1], c[2], 1); } }
}
function toys(s) {
  if (s.pp) { washed(s); return; }
  var w = tint('#d09058'), ir = tint('#a8b4c8'), r = tint('#f0483c'), r2 = tint('#b82c38'), hi = tint('#ff9080'), i, x, y, sn = s.L.sn, hl = s.L.hl * Math.min(1, s.L.pk), wh = RSW();
  for (i = 0; i < 6; i++) dot(55, 59 - i, w); dot(54, 53, r); dot(55, 53, hi); dot(56, 53, r); for (x = 54; x < 57; x++) { dot(x, 60, x === 54 ? mx(ir, [255, 255, 255], 0.45) : ir); dot(x, 61, ir); } for (x = 53; x < 58; x++) dot(x, 62, x === 53 ? CUR[8] : CUR[9]);
  for (y = 0; y < 5; y++) for (x = 0; x < 6; x++) { if (y > 2 && (x === 0 || x === 5)) continue; dot(60 + x, 58 + y, y === 0 ? (x === 0 ? hi : r) : x < 2 ? hi : x > 3 ? r2 : r); } for (x = 1; x < 5; x++) dot(60 + x, 57, CUR[x < 3 ? 8 : 9]); for (x = 0; x < 6; x++) dot(60 + x, 63, CUR[11], 0.3);
  if (sn > 0.4) { x = smooth01(sn, 0.4, 0.8); for (i = 0; i < 6; i++) dot(60 + i, 57, wh, x); for (i = 1; i < 5; i++) dot(60 + i, 56, wh, smooth01(sn, 0.7, 1)); for (i = 54; i < 57; i++) dot(i, 52, wh, x); } else if (hl > 0.3) { x = smooth01(hl, 0.3, 0.8); dot(61, 57, wh, x); dot(63, 57, wh, x); dot(62, 56, wh, x); dot(64, 57, wh, x); }
}
function RSW() { var i = (RN - 1) * 3; return [RS[i], RS[i + 1], RS[i + 2]]; }

/* hailstones run down the spiral road and hop into the moat */
var RD9 = [[78, 22, 32, 24, 1.2], [81, 32, 43, 33, 1.6], [84, 43, 52, 44, 1.6]];
function hailRoll(s) { var a = s.L.hl, i, j, q, u, v, x, y, c = [255, 255, 255], d = CUR[10]; if (a < 0.05) return; for (i = 0; i < 21; i++) { if (hsh(i * 2.7) > a) continue; q = RD9[i % 3]; v = s.t * (0.2 + 0.1 * hsh(i * 3.9)) + hsh(i * 8.3); u = 1 - 2 * (v % 1) * 1.02; x = q[0] + q[1] * u; y = q[2] + (q[3] - q[2]) * (u + 1) / 2 - q[4] * (1 - u * u) - 1 - Math.abs(Math.sin(v * 38)) * 2.2; dot(x, y, c); dot(x + 1, y, c, 0.85); dot(x, y + 1, d, 0.4); } }
/* a shelf of soaked sand, slush or snow lets go of a ledge and slumps down the wall into the moat */
var SLP = [[95, 33, 56], [92, 44, 56], [101, 38, 56], [70, 27, 38], [99, 45, 56], [84, 29, 38]];
function slump(s) {
  var P = s.L, a = Math.max(P.mu, s.sc === 11 ? P.ms * 0.8 : 0), wh = Math.max(P.sn, P.sl), u, n, q, x, y, y0, h, i, k, c, T = a > wh ? 7 : 11; if (Math.max(a, wh) < 0.5) return; u = s.t % T; n = Math.floor(s.t / T) % 6; if (u > 3.4) return; q = SLP[n]; y0 = q[1] + (u < 0.5 ? u * 2 : 1 + (u - 0.5) * (u - 0.5) * 12);
  for (x = -7; x < 8; x++) { h = (4.2 - Math.abs(x) * 0.42) * (0.7 + 0.7 * hsh(x * 3.7 + n)) + Math.min(5, (u > 0.5 ? u - 0.5 : 0) * 4) * hsh(x * 5.1 + n * 3); for (i = 0; i < h; i++) { y = Math.round(y0 - i + hsh(x * 1.9 + n) * 2); if (y < q[1] - 1 || y > q[2]) continue; k = Math.floor(clamp(0.72 - i * 0.1 - x * 0.025 + 0.2 * (hsh(x * 7 + i * 3) - 0.5), 0, 1) * (RN - 1)) * 3; c = wh > a ? RS : RWt; dot(q[0] + x, y, [c[k], c[k + 1], c[k + 2]], Math.min(1, u * 4)); } }
  k = 0.5 + Math.sqrt((q[2] - q[1]) / 12); if (q[2] > 50) splashFan(s, q[0], q[2], (u - k) * 1.3, 8, n);
}
/* the soaked courtyard empties through the arch */
function torrent(s) { var m = s.L.mu * (s.sc === 11 ? 0 : 1), x, y, k, g, q, c = mx(CUR[5], [255, 255, 255], 0.15), c2 = mx(CUR[9], CUR[4], 0.35), c3 = mx(CUR[10], CUR[4], 0.35), a = smooth01(m, 0.25, 0.9); if (a < 0.02) return; for (y = 52; y < 64; y++) { g = y < 57 ? 3 : 3.4 + (y - 56) * 2.4; for (x = Math.round(GX - g); x < GX + g; x++) { q = (x + 0.5 - GX) / g; k = 0.5 * CL9[cdn(q * 34 + 90, y * 3 - s.t * 28)] + 0.5 * CL9[cdn(q * 60 + 40, y * 4 - s.t * 41)] + (hsh(x * 3.1 + 7) - 0.5) * 0.14 - Math.abs(q) * 0.05; bl((y * W + x) * 3, k > 0.54 ? c[0] : k > 0.43 ? c2[0] : c3[0], k > 0.54 ? c[1] : k > 0.43 ? c2[1] : c3[1], k > 0.54 ? c[2] : k > 0.43 ? c2[2] : c3[2], a * 0.92); } } }
/* the lit gate lies on the moat as a trembling path */
function gateLight(s) { var a = s.cg[40] * (HW[2] + HW[1] * 0.7) * (1 - s.L.mu), x, y, w, k; if (a < 0.03 || s.b[7] < 0.6) return; for (y = 58; y < 64; y++) { w = 3 + (y - 57) * 0.45; for (x = Math.floor(GX - w); x < GX + w; x++) { k = nz(x * 5 + s.t * 7, y * 17 - s.t * 2); if (k > 0.36) bl((y * W + x) * 3, 255, 206, 116, a * (0.72 - (y - 58) * 0.07)); } } }

W3.add({ id: 'sandcastle', name: 'Sandcastle', how: 'A great sandcastle on the beach: rain and storm take it down, and swell by swell the sea gives it back', ev: [],
  draw: function (c, o) {
    var k = wk(c, o), s = state(k, c, o), P = s.L; useModel(s);
    skyFill(); var sf = s.sfr || (s.sfr = STORMF.make({ id: 'sandcastle', x0: 0, x1: 128, y1: 44, top: 1, base: 29, ground: 41, free: [4, 54], light: 1, from: -1, size: 'medium', designs: 'A' })); STORMF.step(sf, s.L.th, s.t); s.fa = Math.max(1e-9, sf.flash); heavens(s); if (P.cu > 0.01) cumuli(s); if (P.wi > 0.01) wisps(s); if (P.oc > 0.01) overcast2(s); if (P.ms > 0.01) stormMass(s); if (s.sfr.on) STORMF.draw(s.sfr, fb, 128, 64, HW, [CUR[0], CUR[1], CUR[2]], null, null); if (s.bow > 0) rainbow(s); gull(s);
    shade(s); candles(s); if (P.ic > 0.05) icicles(s); trickles(s); runnels(s); beach(s); castShadow(s); gateLight(s); slides(s); slump(s); treasures(s); swell(s); backwash(s); if (P.bw > 0.05) { breaker(s, 0.5, 0.6); breaker(s, 0, 1); } if (P.mu > 0.2) torrent(s); hailLie(s); hailRoll(s); toys(s); wash(s);
    if (P.fg > 0.01) fogVeil(s); spindrift(s); if (P.ra > 0.01) rainFall(s); hailFall(s); flakes(s);
  } });
/* the model is rebuilt only when something in it moved by a visible step; each picture keeps its own copy */
function useModel(s) {
  var b = s.b, key = Math.round(b[0] * 23) + '_' + Math.round(b[1] * 25) + '_' + Math.round(b[2] * 25) + '_' + Math.round(b[3] * 25) + '_' + Math.round(b[4] * 6) + '_' + Math.round(b[5] * 21) + '_' + Math.round(b[6] * 40) + '_' + Math.round(b[7] * 40) + '_' + Math.round(s.e * EH) + '_' + Math.round(s.eq * 9) + '_' + Math.round(s.pn[0] * 17) + '_' + Math.round(s.pn[1] * 22) + '_' + Math.round(s.pn[2] * 12) + '_' + s.qso + '_' + s.qwe + '_' + Math.round(s.lean * 3);
  if (s.key === key && GW === s) return; s.key = key;
  model(s); GW = s;
}
