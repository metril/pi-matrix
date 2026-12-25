/* Sea of Clouds without people: a stone hut under golden shingles on a lilac crag, a pine combed by the west wind, a stair with a rope rail that goes down into the cloud
   and the station of a small red cable car, all above a slow sea of cloud. On the left the cloud pours over a saddle in dark rock; a snow peak stands behind it like an island.
   The empty car comes up out of the cloud, waits and goes down again. The wind blows from the left, off the sea and onto the crag. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | sea deep, shade, middle, light, crest | horn lit, horn shade | valley light, valley dark | grass light, middle, shade */
var PD = [
  '#1c68d8 #54acf4 #d8f4fc #88acdc #b8d4f0 #f0f8ff #ffffff #5488d0 #88b4e8 #bcdcf8 #ecf8ff #ffffff #64c47c #2c7c8c #98d890 #4c98a4 #bcf060 #68cc5c #289478',
  '#3c74cc #84b8ec #fcf0d8 #7c88c4 #b0bce4 #f8f0f2 #fffdf6 #6878c0 #98a8dc #ccd4f4 #fcf4ee #fffdf4 #80c870 #387890 #b4dc88 #5498a0 #d8f06c #88cc60 #38907c',
  '#0890c4 #48cadc #e4fcf0 #80c8dc #b8e8ec #f0fffc #ffffff #50b0cc #84d0dc #b4eaea #e8fff8 #ffffff #5cd084 #188890 #a0e898 #40a4a8 #d8f868 #7cd85c #1ca080',
  '#8c9cb8 #acbccc #fcf0d0 #7080a4 #8c9cb8 #b0bed0 #d8e0e6 #6c80a4 #8ca2be #b0c2d4 #dae4ea #fcf6e6 #80b08c #4c7890 #a8c4a0 #6c94a4 #b4d080 #7cb074 #488488',
  '#c0d4e2 #d8e8ec #faf6ee #b8ccd8 #ccdce4 #e4eeee #faf8f0 #a8c4d8 #c4dae6 #dae8ee #eef6f4 #fffcf4 #94c0b0 #6c9cb0 #b8d0c4 #8cb0bc #c4dca8 #98c49c #70a4a4',
  '#4c7098 #7494b4 #bcd2d8 #44648a #5c7c9e #7c98b4 #a4bccc #446c90 #648aaa #88aac4 #b0cad8 #dcecec #60a888 #306c88 #84b4a0 #4c8498 #9cd878 #54a874 #287c7c',
  '#5c5c98 #7c7cb0 #b4b4d0 #4c4c8a #6464a0 #8080b4 #a4a4c8 #4c5088 #6a70a6 #8e94c2 #b4b8d8 #dcdcf0 #6c9c98 #444c8c #7c90b0 #545c94 #90c090 #54908c #386484',
  '#1858c0 #60a4ec #ecf8ff #6480c0 #98b4e0 #e4f0ff #ffffff #4c74c8 #7ca4e4 #b4d0f8 #e8f4ff #ffffff #68bc90 #34708c #98ccb0 #5490b0 #b4e888 #6cc484 #30908c',
  '#848a94 #a0a6ac #d4d0c6 #646c7c #7e8692 #a0a8ae #c8ccc8 #647480 #829098 #a2b0b4 #c4cecc #e8e8e0 #84a094 #54707c #98aca4 #68848c #acb898 #84a088 #587c80',
  '#7c94d4 #a4b4e4 #dce0f0 #7c90cc #9caee0 #c0ceee #e4ecfc #849cd8 #a8bcec #c8d6f8 #e6eefe #ffffff #98bcc4 #5c7cb0 #c0d0e8 #88a4cc #b0d0a0 #80b098 #64949c',
  '#3078b4 #80c0d8 #fcecb4 #6c74a8 #9c9cc8 #dcd0dc #fff6e4 #6078b0 #90a4cc #c4cadc #f6ead8 #fffcec #80c078 #38708c #b4cc8c #5c90a0 #dcec6c #90c864 #408c84',
  '#4c5878 #687890 #f4d888 #404a70 #546084 #707c98 #a0a8b8 #445478 #607494 #8090aa #acb8c4 #e4e8e0 #6c9484 #3c5874 #8ca490 #546c84 #a0c078 #5c9470 #386c78'
].map(sp);
var PU = [
  '#2c4ca0 #f0987c #ffe490 #8c5c9c #d87c8c #ffb484 #ffe8a8 #64489c #b05c94 #f0847c #ffbc74 #fff4b0 #d89070 #6c4884 #dc9c7c #7c588c #f4d860 #b0a458 #5c6c84',
  '#5450ac #cc7cb8 #ffbca4 #70589c #b478ac #f8a4a4 #ffd8bc #4858b0 #8468c0 #d484bc #ffb0a8 #ffe8c8 #c08c98 #504c90 #c890a8 #6c64a4 #e8bc80 #a08c78 #5c5c90',
  '#0c6078 #54b09c #fce074 #4c8c8c #a4a48c #fcbc68 #fff098 #246880 #58a090 #b8c07c #fce070 #fffcbc #90b464 #24647c #acc078 #408488 #f8f05c #90c058 #28807c',
  '#565c84 #94848c #ffb468 #4c5074 #746c80 #ac8c88 #ecb888 #4c5478 #786c84 #b08884 #f4b078 #ffe4a0 #a48c78 #4c5878 #a88c84 #64647c #d0bc6c #808c68 #4c607c',
  '#9c88b0 #cca8b0 #fce0b4 #b09cb4 #ccacb0 #e8c4b0 #fce0bc #8c78ac #b494b0 #e4bcb0 #fcd8b0 #fff4d0 #bca494 #8c809c #ccac9c #a08ca4 #d8c488 #a8a88c #808c94',
  '#28466f #54708e #f4b898 #243e66 #3e5a80 #64788e #b09c9c #264670 #46688c #78889e #cca4a0 #ffd4b0 #708c80 #305470 #7c8c8c #446480 #a0b86c #509068 #28586c',
  '#443870 #68548c #c08c98 #382e64 #503f78 #705c8c #9c7c98 #3c3464 #584a7e #866a98 #b88ca8 #e8bcbc #746c84 #443c6c #786484 #50447c #7c8c78 #4c6c74 #34486c',
  '#1c48a4 #7094cc #fce8ac #6470b0 #a898c0 #fcc8a4 #fff0cc #3c5cac #7484c4 #c098b8 #fcc09c #fff4cc #a4a48c #44608c #b4a090 #6478a4 #f0e084 #90b478 #407c8c',
  '#5c6068 #88807e #d8b088 #4c525c #6a6a72 #8c8684 #b8a490 #4c5864 #6e747a #968e8a #c8aa90 #ecd4b0 #848480 #505c6c #90847c #60687c #b0a880 #7c8c78 #506874',
  '#5464bc #b094cc #fcc4c0 #6c6cb4 #9c88c0 #dca8bc #fcd4c8 #6470bc #988ccc #ccacd0 #f8ccd0 #fff4f0 #b0a0b8 #6468a4 #c0a8c4 #8488b8 #c8b890 #889488 #60789c',
  '#144864 #54908c #fcbc74 #2c4064 #545c80 #a87888 #fcb884 #28486c #505a80 #a07084 #f0a078 #ffe09c #8c9068 #28586c #a49470 #44687c #e0cc60 #78a060 #28706c',
  '#2c344c #505064 #f48c50 #282c42 #3c4056 #5a5668 #a07470 #2c3854 #484c66 #746070 #bc7c68 #fcb87c #787868 #343f58 #84705c #444c60 #9c945c #4c6c58 #284858'
].map(sp);
var PN = [
  '#0c1a54 #1c3c84 #5c84bc #2c3c70 #445c94 #7490c4 #b4ccf0 #183070 #2c509c #4c7cc0 #88b0e4 #e4f0ff #4c8c9c #203c70 #48809c #203c70 #84bcb8 #3c8494 #1c4c70',
  '#1c1c60 #3c3c8c #7c7cbc #34346c #54549c #8c8ccc #ccccf8 #282868 #444c9c #7078c4 #acb4ec #f0f0ff #6c80ac #303078 #6070ac #30387c #90b0c4 #54749c #2c4478',
  '#063448 #147080 #60b8b4 #1c4c60 #347484 #6cacb8 #b4e4e8 #0c4c60 #1c7888 #48a8ac #94d8d4 #e8fff4 #4ca494 #184c64 #489498 #1c5468 #90d8b4 #3c9490 #145c70',
  '#2c3856 #4c5c7c #b0bcc4 #28344e #3e4e6c #607090 #90a0b8 #2c3c5c #465c7e #6a82a0 #98acc0 #d4dcdc #648890 #30445c #607c90 #344c68 #84aca4 #487484 #244862',
  '#2c3c58 #485c7c #a8bcc8 #34445e #48607c #7088a0 #b4c8d8 #344c6c #506a88 #7490a8 #a0b8c8 #d8e4e4 #5c8494 #344c68 #5c7c90 #3c5470 #7ca4a0 #487888 #2c5470',
  '#162848 #2c4868 #7494ac #16263f #263c5a #40587a #6c84a0 #182e50 #2c4c70 #4c7090 #7c9cb4 #bcd4dc #407c84 #1c3c5c #487088 #244058 #649898 #306c78 #184860',
  '#201c4c #383470 #7470a4 #1c183e #2c2858 #444274 #6c6a9c #221e4c #38366c #58589a #8484bc #c0c0e4 #4c5c88 #282858 #4c5484 #2c2c60 #5c849c #385878 #20345c',
  '#0c2068 #2c54a0 #88b4dc #2c4480 #4c6cac #94b4e4 #e0f0ff #1c3878 #3460ac #608ccc #a0c4f0 #f0f8ff #5494a8 #284878 #548cac #2c5088 #90c4d0 #488cac #245884',
  '#30343c #4c5058 #90949a #282c34 #3c4048 #585c64 #888c90 #30363e #4a5058 #6c747a #969c9e #ccccc8 #64747c #383f48 #647078 #40484f #809c98 #546c74 #345058',
  '#28346c #4c5ca0 #a4b0dc #2c3a70 #4858a0 #7888c8 #b8c8f0 #344484 #5064ac #7890d0 #acc0f0 #f0f6ff #7090b4 #3c4c84 #7088bc #44588c #78a0b0 #507898 #34547c',
  '#14184c #343c78 #8478ac #1c1c44 #343468 #605c94 #a8a4d0 #20244e #383f78 #6468a4 #a49cd0 #ece4fc #548090 #2c3464 #54749c #2c3868 #80a8b0 #40788c #204c68',
  '#141a28 #28323f #78806c #12161f #1f2632 #353f4c #5c6870 #18222f #2c3a48 #4c5c68 #7c8c90 #c0ccc4 #48646c #20303c #4c6068 #283844 #587c70 #305450 #1c3840'
].map(sp);
var CN = W * H, HY = 22, CW = 192, CH = 27, SW = 256;
var NV = (function () { var a = new Float32Array(4096), i; for (i = 0; i < 4096; i++) a[i] = hsh(i * 2.73 + 41); return a; })();
/* smooth noise that repeats every p cells across */
function pn(x, y, p) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, a, b; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); i = ((i % p) + p) % p; a = (i + 1) % p; b = ((j + 1) & 63) << 6; j = (j & 63) << 6; var u = NV[j + i], v = NV[b + i]; u += (NV[j + a] - u) * f; v += (NV[b + a] - v) * f; return u + (v - u) * g; }
function n2(x, y) { return pn(x, y, 64); }
function fbm(x, y, p) { return pn(x, y, p) * 0.56 + pn(x * 2 + 7, y * 2 + 3, p * 2) * 0.29 + pn(x * 4 + 3, y * 4 + 9, p * 4 > 64 ? 64 : p * 4) * 0.15; }
function near(a, b, r) { return a + clamp(b - a, -r, r); }

/* ---------- the place, worked out once ---------- */
var VT = null, VR, VH, GB, TC9, QP, HP, RP, PTU, PTN;
var DIGR, DIGD, YM, CGT, CGA, CGB, CGC, CGL;
/* the left ridge and its saddle */
function ridge(x) { var a = [[-2, 28], [3, 27.4], [7, 30], [11, 35.4], [15, 37], [19, 36.6], [23, 33.6], [26, 29.6], [29, 28.4], [32, 31.6], [35, 38], [38, 44], [42, 55], [45, 64]], i; for (i = 0; i < a.length - 2 && x > a[i + 1][0]; i++); var f = clamp((x - a[i][0]) / (a[i + 1][0] - a[i][0]), 0, 1); return a[i][1] + (a[i + 1][1] - a[i][1]) * f + (n2(x * 0.5, 7) - 0.5) * 1.6; }
function place() {
  if (VT) return; var x, y, i, d, u, v, a, b, f; VT = new Float32Array(CN); VR = new Float32Array(CN); VH = new Float32Array(CN); GB = new Float32Array(CN); TC9 = new Float32Array(CN); PTU = new Float32Array(CN); PTN = new Float32Array(CN); DIGR = new Float32Array(W); DIGD = new Float32Array(W); QP = []; HP = []; RP = [];
  for (x = 0; x < W; x++) { DIGR[x] = Math.exp(-Math.pow((x - 25) / 8, 2)) + Math.exp(-Math.pow((x - 74) / 8.5, 2)); DIGD[x] = Math.exp(-Math.pow((x - 77) / 15, 4)) + 0.8 * Math.exp(-Math.pow((x - 16) / 13, 4)); }
  for (y = HY; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; v = (y - HY) / (H - HY); u = (x - 62) / (0.2 + v) * 0.03;
    /* valley: long folded hills, paler toward the horizon, woods, one river */
    a = Math.log(1 + v * 10) * 2.6; b = n2(u * 1.1 + 20, a * 1.3) * 0.8 + n2(u * 3 + 3, a * 2.6 + 9) * 0.2; VT[i] = clamp(0.5 + (b - 0.5) * 2.1, 0, 1); VH[i] = clamp(0.92 - v * 1.7, 0.08, 0.92);
    f = 26 + 16 * Math.sin(v * 5.2 + 0.4) + v * 6; VR[i] = Math.abs(x - f) / (0.6 + v * 3.4);
    a = (x - 49) / 15; b = (y - 45.5) / 6.4; GB[i] = clamp((1.18 - Math.sqrt(a * a + b * b) + (n2(x * 0.22, y * 0.3 + 14) - 0.5) * 0.5) * 1.6, 0, 1);
    a = (x - 57) / (3.2 + (y - HY) * 0.42); PTU[i] = Math.exp(-a * a) * 0.85 + 0.3 * Math.exp(-a * a / 7); a = (x - 65) / (2.6 + (y - HY) * 0.24); PTN[i] = Math.exp(-a * a) + 0.25 * Math.exp(-a * a / 6); }
  /* the snow peak: steep west wall, long broken east shoulder */
  for (x = 0; x < 44; x++) { u = x - 18; d = u < 0 ? -u * 0.82 : u < 7 ? u * 0.95 : 6.6 + (u - 7) * 0.52; v = 13.4 + d + (n2(x * 0.45, 30) - 0.5) * 2.2; for (y = Math.round(v); y < 34; y++) { a = u + (y - 15) * 0.16 + (n2(x * 0.3, y * 0.5 + 40) - 0.5) * 5; QP.push([y * W + x, a < 0 ? 0 : 1, clamp((y - 25 - (n2(x * 0.4, y * 0.3 + 3) - 0.5) * 9) / 3, 0, 1), clamp((y - 24) / 10, 0, 1)]); } }
  /* green horns, steep as sugar loaves, each leaning its own way */
  function horn(cx, top, base, wl, wr, pw, sd) { for (y = top; y < base; y++) { d = (y - top + 0.6) / (base - top); a = cx - wl * Math.pow(d, pw) + (n2(y * 0.6, sd) - 0.5) * wl * 0.2; b = cx + wr * Math.pow(d, pw * 0.86) + (n2(y * 0.6, sd + 5) - 0.5) * wr * 0.2; for (x = Math.round(a); x <= Math.round(b); x++) { u = (x - a) / Math.max(1, b - a); HP.push([y * W + x, clamp((0.5 + (n2(x * 0.5 + sd, y * 0.35) - 0.5) * 0.6 - u) * 3 + 0.5, 0, 1), clamp((y - top) / (base - top), 0, 1), base]); } } }
  horn(47, 20, 30, 3.6, 5.2, 0.7, 60); horn(55, 24, 30, 2.4, 3, 0.7, 72);
  for (x = 0; x < 48; x++) { v = ridge(x); for (y = Math.round(v); y < 64; y++) { d = y - v; u = ridge(x + 2) - ridge(x - 2); RP.push([y * W + x, clamp(0.72 + u * 0.12 - d * 0.045 + (n2(x * 0.28 + d * 0.3, y * 0.24 + 11) - 0.5) * 0.9, 0, 1), clamp(d / 20, 0, 1), d]); } }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) TC9[y * W + x] = clamp(0.5 + (n2(x * 0.15, y * 0.4 + 3) * 0.7 + n2(x * 0.4 + 5, y * 0.8) * 0.3 - 0.5) * 1.4, 0, 1);
  crag9();
}

/* ---------- the sea: seven long swells one behind the other, each with a calm shape and a storm shape ---------- */
var BY = [23, 25, 28.4, 33, 39, 47, 56.5, 63], SS = [0.4, 0.55, 0.8, 1.15, 1.6, 2.2, 2.8, 3], AC = [0.6, 1.1, 1.9, 2.9, 4, 5.4, 6, 10], AR = [1, 2, 3.4, 6, 9.4, 12, 11, 11], SEA = null, DM = 22;
function swells(n, rough, r) { /* gentle back, crest, short steep front in the direction of travel; every one another length and height */
  var h = new Float32Array(SW), x, i, q, L = [], a = 0, s = SS[n], t; while (a < SW - 12 * s) { q = (rough ? 20 : 26) * s * (0.8 + r() * 1.3); L.push([a, q * 1.35, 0.35 + r() * 0.65]); a += q * (0.8 + r() * 0.25); }
  for (x = 0; x < SW; x++) { for (i = 0; i < L.length; i++) { t = ((x - L[i][0]) % SW + SW) % SW / L[i][1]; if (t >= 1) continue; q = rough ? (t < 0.76 ? Math.pow(t / 0.76, 1.9) : Math.pow(1 - (t - 0.76) / 0.24, 0.8)) : t < 0.66 ? smooth01(t, 0, 0.7) : 1 - Math.pow((t - 0.66) / 0.34, 1.7); q *= L[i][2]; if (q > h[x]) h[x] = q; } q = Math.min(64, Math.round(SW / (7 * s))); h[x] = h[x] * 0.8 + pn(x * 8 / SW, n * 3 + 1, 8) * 0.16 + (pn(x * q / SW, n + 20, q) - 0.4) * (rough ? 0.2 : 0.3) + (pn(x * 64 / SW, n + 30, 64) - 0.5) * 0.14 * Math.min(1, 1.6 / s); }
  return h;
}
function sea9() {
  if (SEA) return; SEA = []; var n, m, x, d, r = rng(77);
  for (n = 0; n < 8; n++) { var o = { h: [swells(n, 0, r), swells(n, 1, r)], t: [new Float32Array(SW * DM), new Float32Array(SW * DM)], pk: [] }, s = SS[n];
    for (m = 0; m < 2; m++) { var h = o.h[m], T = o.t[m], f1 = Math.max(4, Math.round(SW / (26 * s))), f2 = Math.min(64, Math.round(SW / (9 * s))), sl, e, q, z, u; if (f1 > 64) f1 = 64;
      for (x = 0; x < SW; x++) { sl = (h[(x + 3) % SW] - h[(x + SW - 3) % SW]) * (m ? AR[n] : AC[n]) / (2 * s); for (d = 0; d < DM; d++) {
        /* light lies on the crest as a band of uneven depth whose lower edge is combed back in long fingers */
        z = d / s; u = x + d * 2.6; e = pn(u * f1 / SW, z * 0.3 + n * 5, f1) * 0.6 + pn(u * f2 / SW + 3, z * 0.55 + n * 7, f2) * 0.4; e = clamp(0.5 + (e - 0.5) * 1.9, 0, 1);
        q = z / (0.5 + e * (m ? 3.2 : 4.4) * (0.35 + 0.65 * clamp(h[x], 0, 1)));
        T[d * SW + x] = clamp((m ? 0.98 : 0.97) - (m ? 0.72 : 0.6) * smooth01(q, 0.1, 1.45) + (e - 0.5) * 0.24 * smooth01(q, 0.7, 1.6) + (m ? clamp(sl, -2, 0.6) * 0.2 * Math.exp(-Math.max(0, d - 1) / (4 * s)) : clamp(sl, -1, 0.5) * 0.12 * Math.exp(-d / (3 * s))), 0, 0.99); } } }
    for (x = 0; x < SW; x++) { m = o.h[0]; q = Math.round(10 * s); if (m[x] > 0.55 && m[x] >= m[(x + q) % SW] && m[x] >= m[(x + SW - q) % SW] && m[x] >= m[(x + 1) % SW] && m[x] > m[(x + SW - 1) % SW]) if (!o.pk.length || x - o.pk[o.pk.length - 1] > 16 * s) o.pk.push(x); }
    SEA.push(o); }
}
var CR = [], YB = new Float32Array(W); (function () { for (var i = 0; i < 9; i++) CR.push(new Float32Array(W)); })();
function crests(k, S, n0) {
  var n, x, o, sx, i, i2, f, a, b, ca = S.ca9, ro = S.ro, lv, he, c, h0, h1; for (n = n0; n < 8; n++) { o = SEA[n]; h0 = o.h[0]; h1 = o.h[1]; c = CR[n]; sx = S.sx[n]; lv = S.lv * [0, 0.12, 0.3, 0.6, 1, 1.35, 1.6, 0][n]; he = Math.sin(k.t * (0.5 - n * 0.03) + n * 1.9) * (0.1 + n * 0.13) * (0.7 + ro * 1.6);
    for (x = 0; x < W; x++) { a = x - sx; i = Math.floor(a); f = a - i; i = ((i % SW) + SW) % SW; i2 = (i + 1) & 255; c[x] = BY[n] + lv + he - ((h0[i] + (h0[i2] - h0[i]) * f) * AC[n] * ca + (h1[i] + (h1[i2] - h1[i]) * f) * AR[n] * ro) + (n > 0 && n < 6 ? (DIGR[x] * S.dr + DIGD[x] * S.dd) * (0.5 + n * 0.3) : 0); } }
  CR[8].fill(64); c = CR[7]; for (x = 0; x < W; x++) c[x] += S.tide * (0.3 + 0.7 * smooth01(x, 0, 96)) + Math.sin(k.t * 0.42 + x * 0.02) * 1.3;
}
var RSEA = []; (function () { for (var i = 0; i < 8; i++) RSEA.push(new Float32Array(96)); })();
function searamps(k, S, Q, n0) { var n, i, j, t, c, a = [0.62, 0.42, 0.24, 0.1, 0, 0, 0, 0], z = Q[2], st = [Q[7], Q[8], Q[9], Q[10], Q[11]], R; for (n = n0; n < 8; n++) { R = RSEA[n]; for (i = 0; i < 32; i++) { t = i / 31 * 4; j = Math.min(3, Math.floor(t)); t -= j; for (c = 0; c < 3; c++) R[i * 3 + c] = lerp(st[j][c] + (st[j + 1][c] - st[j][c]) * t, z[c], a[n]); } } }
function sealayer(k, S, Q, n) {
  var o = SEA[n], c = CR[n], nx = CR[n + 1], t0 = o.t[0], t1 = o.t[1], R = RSEA[n], x, y, y0, y1, i, i2, f, a, j, d, v, p, g, sx = S.sx[n], ro = S.ro9, uw = k.path9, nw = k.pathN, gap = n < 7 ? k.gapv : 0, isl = n < 7 ? S.isl : 0, thin = gap > 0.01 || isl > 0.01, t = k.t, lf = S.lsea, lx = S.lx, ly = S.ly, gq = k.gq, dg = S.dr + S.dd, bk = k.back, oc = SS[n], os = n < 3 ? 0.17 : 0.28;
  for (x = 0; x < W; x++) { y0 = Math.floor(c[x]); y1 = Math.min(H - 1, Math.ceil(nx[x]) + 1); if (n < 7 && y1 > YM[x]) y1 = YM[x]; if (y0 < 0) y0 = 0; if (y1 < y0) continue; a = x - sx; i = Math.floor(a); f = a - i; i = ((i % SW) + SW) % SW; i2 = (i + 1) & 255;
    for (y = y0; y <= y1; y++) { d = y - c[x]; a = d < 0 ? 1 + d : 1; if (a <= 0.02) continue; d = d < 0 ? 0 : d > DM - 1.01 ? DM - 1.01 : d; var dd = d | 0, r0 = dd * SW; v = t0[r0 + i] + (t0[r0 + i2] - t0[r0 + i]) * f; if (ro > 0) { g = t1[r0 + i] + (t1[r0 + i2] - t1[r0 + i]) * f; v += (g - v) * ro; }
      p = y * W + x; if (thin) { g = 1.35 - gap * GB[p] * 2.7 - isl * 2.5 + (n2((x - sx * 0.5) * 0.09, y * 0.2 + t * 0.03) - 0.5) * 1.1; g *= 2.2; if (g <= 0.02) continue; if (g < 1) { a *= g; v += (1 - g) * 0.12; } }
      /* hollow behind the next swell */
      g = nx[x] - y; if (g < oc * 5) v -= (g < 0 ? os : os * (1 - g / (oc * 5))) * (0.35 + v * 0.65); if (bk > 0) v = v - bk * (0.16 - 0.22 * (d < 1.6 ? 1 : 0)); if (uw > 0) v += PTU[p] * uw * (0.18 + v * 0.62); if (nw > 0) v += PTN[p] * nw * (0.12 + v * 0.7); if (dg > 0.02 && n < 6) v -= (DIGR[x] * S.dr + DIGD[x] * S.dd) * 0.2;
      g = 0; if (lf > 0) { g = 1 - Math.sqrt((x - lx) * (x - lx) + (y - ly) * (y - ly) * 3.4) / 30; g = g > 0 ? g * lf : 0; v += g * 0.5; }
      dd = v * 31 | 0; dd = dd < 0 ? 0 : dd > 31 ? 31 : dd; dd *= 3; j = p * 3; var q0 = R[dd], q1 = R[dd + 1], q2 = R[dd + 2]; if (g > 0) { g *= 0.6; q0 += (gq[0] - q0) * g; q1 += (gq[1] - q1) * g; q2 += (gq[2] - q2) * g; }
      fb[j] += (q0 - fb[j]) * a; fb[j + 1] += (q1 - fb[j + 1]) * a; fb[j + 2] += (q2 - fb[j + 2]) * a; } }
}
/* spray torn off the crests by the wind: long tapering veils that lift and stream away to the right */
function spray(k, S, Q, n) {
  var v = S.spr, o = SEA[n], c = CR[n], i, j, x0, x, y, L, p, a, h, q = Q[11], s = SS[n], w; if (v < 0.03) return;
  for (i = 0; i < o.pk.length; i++) { x0 = ((o.pk[i] + S.sx[n]) % SW + SW) % SW; if (x0 > 190) x0 -= SW; if (x0 < -40 || x0 > W + 4) continue; p = 0.5 + 0.5 * Math.sin(k.t * 0.9 + i * 2.3 + n * 1.7); L = (14 + 7 * p) * s; if (L > 34) L = 34;
    for (j = -3 * s; j < L; j++) { x = Math.round(x0 + j); if (x < 0 || x >= W) continue; w = clamp(j / L, 0, 1); y = c[clamp(Math.round(x0 + Math.min(j, 3)), 0, W - 1)] - (Math.pow(w, 0.8) * 5.4 * s * (0.5 + p * 0.5)) + (n2(j * 0.12 + i * 7 - k.t * 1.1, n) - 0.5) * 3 * s * w; h = (2.4 * (1 - w) + 0.7) * s * (0.55 + 0.45 * n2(j * 0.3 + i * 3 - k.t * 2.2, n + 9)); a = v * (1 - w * w) * 0.9 * clamp((j + 3 * s) / (4 * s), 0, 1); for (var e = 0; e < h; e++) dot9(x, y + e, q, a * (e > h - 1.4 ? 0.5 : 1)); } }
}
/* surf: a swell meets the ridge and bursts upward in one torn, leaning fan */
function surf(k, S, Q) {
  var i, m, p, h, w, x, y, u, v, d, a, cx, yb, ro = S.ro, q = Q[11], q2 = Q[10], n, T = 7.4, big, r3 = mix(Q[9], Q[10], 0.5); for (i = 0; i < 2; i++) { p = ((k.t + i * 3.9) % T) / T; big = i ? 0.72 : 1; m = Math.sin(Math.min(1, p * 1.5) * PI); if (p > 0.667 || m < 0.03) continue; m = Math.pow(m, 0.8); h = (5 + S.wn * 6 + ro * 25) * big * m; w = (7 + ro * 13) * (0.6 + p * 0.8); cx = (i ? 58 : 65) + p * (3 + ro * 14); yb = (i ? 63 : 60); if (S.fg > 0.5) continue;
    for (y = Math.max(12, Math.floor(yb - h - 2)); y <= yb; y++) for (x = Math.floor(cx - w); x <= cx + w + h; x++) { if (x < 0 || x >= W) continue; v = (yb - y) / Math.max(1, h); u = (x - cx - v * h * 0.55) / w; n = n2(x * 0.26 + i * 11 - k.t * 0.8, y * 0.2 + k.t * 1.1) * 0.72 + n2(x * 0.6 - k.t, y * 0.45 + k.t * 1.6 + i * 5) * 0.28; d = 1 - Math.abs(u) * (0.8 + v * 0.7) - v * 0.62 + (n - 0.5) * 1.5 * (0.35 + v); a = clamp(d * 2.6, 0, 1) * (0.94 - p * 0.35); if (a > 0.05) dot9(x, y, n > 0.5 ? q : n > 0.3 || v > 0.6 ? q2 : r3, a); } }
}
/* cloud that has climbed the saddle from behind and pours down the near side */
function pour(k, S, Q) {
  var v = S.fal, x, y, d, c, w, e, a, n, h, g, s, t = S.ft, q0 = Q[11], q1 = mix(Q[10], Q[11], 0.68), q2 = mix(Q[10], Q[11], 0.36); if (v < 0.03) return;
  for (x = 0; x < 42; x++) { /* strands one or two pixels wide, each with its own pace, tone and length */
    s = Math.floor(x * 0.72); h = hsh(s * 5 + 3); g = hsh(s * 11 + 7);
    for (y = 30; y < 53; y++) { d = y - 36; c = 16 + (d > 0 ? d * 0.28 : 0); w = d < 0 ? (6.5 - d * 1.1) * v : (5.4 + Math.pow(d, 1.2) * 0.36) * (0.55 + v * 0.6); e = w - Math.abs(x - c) + (pn(y * 0.3 - t * 0.9, s, 64) - 0.5) * 1.6; a = clamp(e + 0.6, 0, 1);
      if (d < 0) a *= clamp((d + 4.6 * v + (n2(x * 0.2 + t * 0.2, 3) - 0.5) * 2) / 1.6, 0, 1); else a *= clamp((v * 2 - d * 0.13 * (1.25 - Math.min(1.2, v))) * 1.7 + (h - 0.5) * 0.5, 0, 1); if (a < 0.04) continue;
      n = pn(y * 0.15 - t * (0.8 + g * 0.25) + h * 40, s + 5, 64) * 0.7 + h * 0.45; dot9(x, y, d < h * 6 - 1 && d > -3 || n > 0.66 ? q0 : n > 0.42 ? q1 : q2, a); } }
}

/* ---------- clouds above ---------- */
var CM = [], LD = [[-0.52, -0.66, 0.54], [-0.8, 0.34, 0.46], [-0.5, -0.66, 0.53]], IB = null;
function cmap(w, h) { return { w: w, h: h, d: new Float32Array(w * h).fill(-1), v: [new Float32Array(w * h), new Float32Array(w * h), new Float32Array(w * h)] }; }
/* one standing cloud: swellings of very different size run together, edges torn by noise, flat underneath */
function mass(m, E, base, sd, wr, sf, wv) {
  var w = m.w, h = m.h, n = w * h, z = new Float32Array(n), e = new Float32Array(n), x, y, i, j, l, p, u, v, r, a, b, q;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { a = x + (fbm(x * 0.17 + sd, y * 0.19 + sd, 64) - 0.5) * wr + (n2(x * 0.42 + sd, y * 0.46) - 0.5) * wr * 0.42; b = y + (fbm(x * 0.15 + 9 + sd, y * 0.2 + 5, 64) - 0.5) * wr * 0.7; i = y * w + x; e[i] = -1;
    for (j = 0; j < E.length; j++) { p = E[j]; u = a - p[0]; if (u > w / 2) u -= w; if (u < -w / 2) u += w; u /= p[2]; v = (b - p[1]) / p[3]; r = u * u + v * v; if (r < 1) { q = Math.sqrt(1 - r) * Math.min(p[2], p[3]); if (q > z[i]) z[i] = q; } r = (1 - Math.sqrt(r)) * Math.min(p[2], p[3]) * sf; if (r > e[i]) e[i] = r; }
    q = (base - y + (n2(x * 0.12 + sd, 3) - 0.5) * 1.4) * 0.9; if (q < e[i]) e[i] = q; }
  for (l = 0; l < 2; l++) { var z2 = new Float32Array(n); for (y = 0; y < h; y++) for (x = 0; x < w; x++) { i = y * w + x; z2[i] = (z[i] * 2 + z[y * w + (x + 1) % w] + z[y * w + (x + w - 1) % w] + z[Math.min(h - 1, y + 1) * w + x] + z[Math.max(0, y - 1) * w + x]) / 6; } z = z2; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { i = y * w + x; if (e[i] <= m.d[i]) continue; m.d[i] = Math.min(1, e[i]); u = z[y * w + (x + w - 1) % w] - z[y * w + (x + 1) % w]; v = z[Math.max(0, y - 1) * w + x] - z[Math.min(h - 1, y + 1) * w + x]; q = Math.sqrt(u * u + v * v + 1.7); u /= q; v /= q; a = 1.3 / q;
    for (j = 0; j < 3; j++) { r = LD[j]; b = 0.38 + 0.62 * (u * r[0] + v * r[1] + a * r[2] * 0.7) + (fbm(x * 0.09 + sd, y * 0.12, 64) - 0.5) * 0.16; b -= (j === 1 ? 0.12 : 0.44) * smooth01(y, base - (wv || 7), base); m.v[j][i] = clamp(b, 0.02, 0.99); } }
  return m;
}
function sheet(f) { var m = cmap(CW, CH), x, y, i, q, j; for (y = 0; y < CH; y++) for (x = 0; x < CW; x++) { i = y * CW + x; q = f(x, y); m.d[i] = clamp(q[0], -1, 1); for (j = 0; j < 3; j++) m.v[j][i] = clamp(q[1] + (j === 1 ? (y / CH - 0.4) * 0.5 : 0), 0.02, 0.99); } return m; }
function skies9() {
  if (CM.length) return;
  CM[0] = sheet(function (x, y) { var a = fbm((x - y * 2.2) * 8 / CW, y * 0.3 + 5, 8), e = Math.min(1, y / 5, (19 - y) / 6); return [(a - 0.6) * 3 * e - (1 - e), 0.8]; });
  CM[1] = mass(mass(cmap(CW, CH), [[82, 13, 17, 6], [76, 8, 10, 6.4], [90, 10, 9, 5], [66, 14, 9, 3.4], [100, 14, 8, 2.8]], 16.4, 11, 5, 0.8), [[4, 9, 16, 3.6], [12, 6.4, 9, 4], [176, 10.6, 12, 2.4]], 11.4, 23, 4.6, 0.8);
  CM[2] = sheet(function (x, y) { var q = x - y * 3, a = pn(q * 5 / CW, y * 0.3 + 7, 5) * 0.62 + pn(q * 15 / CW + 3, y * 0.7, 15) * 0.38, e = Math.min(1, (20 - y) / 7); return [(a - 0.55) * 4.4 * e - (1 - e), 0.55 + (a - 0.5) * 1.3]; });
  function deck(sx, sy, sl, lo, g, sd, hem, hr) { return function (x, y) { var a = pn((x - y * sl) * sx / CW + sd, y * sy + sd, sx) * 0.62 + pn((x - y * sl) * sx * 3 / CW + 5, y * sy * 2.1 + sd, sx * 3) * 0.38, h = hem + (pn(x * 6 / CW, sd, 6) - 0.5) * hr * 2 + (pn(x * 24 / CW, sd + 4, 24) - 0.5) * hr * 0.8; return [(h - y) * 0.55, lo + (a - 0.5) * g - 0.14 * smooth01(y, h - 6, h)]; }; }
  /* cloudy: a second deck, level underneath, with a strip of light between it and the sea */
  CM[3] = sheet(deck(4, 0.26, 1.6, 0.56, 0.9, 5, 16.6, 1.3));
  CM[4] = sheet(function (x, y) { return [0.5, 0.7]; });
  CM[5] = sheet(deck(5, 0.2, -1.2, 0.46, 0.95, 21, 15, 2.6));
  CM[6] = sheet(function (x, y) { var a = pn(x * 6 / CW, y * 0.09 + 3, 6), b = pn(x * 17 / CW + 2, y * 0.07 + 8, 17); return [1, 0.4 + (a - 0.5) * 0.8 + (b - 0.5) * 0.26 + 0.24 * smooth01(y, 14, 25)]; });
  CM[7] = mass(cmap(CW, CH), [[80, 8, 26, 7], [70, 4, 12, 7], [92, 3, 14, 7], [104, 8, 13, 5], [57, 10, 11, 3.4]], 13.6, 31, 6, 0.7, 7);
  CM[8] = sheet(deck(3, 0.3, 2.4, 0.44, 0.9, 33, 20, 1.8));
  CM[9] = sheet(function (x, y) { var a = pn((x - y * 2.6) * 3 / CW + 2, y * 0.13 + 47, 3) * 0.66 + pn((x - y * 2.6) * 9 / CW + 2, y * 0.3 + 40, 9) * 0.34; return [1, 0.6 + (a - 0.5) * 0.8]; });
  CM[10] = sheet(function (x, y) { var a = pn(x * 4 / CW + 1, y * 0.5 + 3, 4) * 0.7 + pn(x * 12 / CW, y * 0.9, 12) * 0.3, e = 1 - Math.abs(y - 18.5) / 3.4; return [(a - 0.55) * 4 * e - Math.max(0, 1 - e * 2), 0.5]; });
  /* storm: one mass that leans in from the right, torn hem, a low pale gap on the left */
  CM[11] = sheet(function (x, y) { var hem = 17 + 6 * smooth01(Math.abs(((x + 160) % CW) - 96), 20, 90) + (pn(x * 32 / CW, 2, 32) - 0.5) * 2.6 + (pn(x * 12 / CW, 5, 12) - 0.5) * 3, u = y - 11 * Math.sin(x * TAU / CW + 1) + (pn(x * 4 / CW, y * 0.12, 4) - 0.5) * 12, a = pn(x * 4 / CW + 3, u * 0.15, 4) * 0.68 + pn(x * 12 / CW + 3, u * 0.32 + 5, 12) * 0.32; return [(hem - y) * 0.6, 0.46 + (a - 0.5) * 1.25 - 0.2 * smooth01(y, hem - 6, hem)]; });
  /* partly: low cloud lies in long islands over the valley, small and flat far off, broad close by */
  IB = [mass(cmap(SW, 9), [[20, 5, 22, 2.2], [30, 4, 10, 2.6], [72, 5, 18, 1.9], [116, 5, 24, 2.4], [122, 3.6, 10, 2.6], [168, 5, 17, 2], [212, 5, 23, 2.3], [202, 4, 9, 2.6]], 6.4, 3, 2.4, 0.9, 3),
    mass(cmap(SW, 13), [[24, 8, 27, 3.8], [14, 6, 12, 4.4], [86, 8, 23, 3], [96, 6.6, 10, 3.6], [150, 8, 30, 4], [160, 5.4, 14, 4.4], [218, 8, 25, 3.2], [207, 6.6, 10, 3.8]], 10, 9, 3.4, 0.9, 5),
    mass(cmap(SW, 18), [[30, 11, 30, 4.6], [44, 8, 13, 5.4], [16, 9.6, 10, 4], [124, 11, 25, 4], [112, 8.6, 11, 4.8], [206, 11, 31, 5], [222, 8, 14, 5.4], [190, 9.6, 11, 4]], 14, 17, 4.6, 0.9, 7)];
}
var IY = [25, 30, 41], ISP = [0.9, 1.7, 3];
function islands(k, S, Q, b) {
  var v = S.isl, m = IB[b], x, y, a, i, j, n, f, ox, p, p2, d, t, R = k.RI; if (v < 0.03) return; ox = S.ix[b]; for (y = 0; y < m.h; y++) for (x = 0; x < W; x++) { if (y + IY[b] > YM[x]) continue; a = x - ox; p = Math.floor(a); f = a - p; p = ((p % SW) + SW) % SW; p2 = (p + 1) & 255; i = y * SW; d = m.d[i + p] + (m.d[i + p2] - m.d[i + p]) * f + (v - 1) * 1.5; if (d <= 0.02) continue; if (d > 1) d = 1; i += f < 0.5 ? p : p2; t = m.v[0][i] * k.dw + m.v[1][i] * k.uW + m.v[2][i] * k.nW; n = ((y + IY[b]) * W + x); if (k.path9 > 0) t += PTU[n] * k.path9 * 0.4; if (k.pathN > 0) t += PTN[n] * k.pathN * 0.35; n = clamp(t * 24 | 0, 0, 23) * 3; j = ((y + IY[b]) * W + x) * 3; fb[j] += (R[n] - fb[j]) * d; fb[j + 1] += (R[n + 1] - fb[j + 1]) * d; fb[j + 2] += (R[n + 2] - fb[j + 2]) * d; }
}
function islshade(S, x, y) { var b, m, r = 0, i, d; for (b = 0; b < 3; b++) { m = IB[b]; i = y - IY[b] - 3 - b; if (i < 0 || i >= m.h) continue; d = m.d[i * SW + (((Math.floor(x - 3 - b * 2 - S.ix[b]) % SW) + SW) % SW)]; if (d > r) r = d; } return r > 1 ? 1 : r; }

/* ---------- colours of the moment ---------- */
function tints(k, w) { var i, j, n, q, Q = [], a, b, c; for (j = 0; j < 19; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0.002) { a = PD[i][j]; b = PU[i][j]; c = PN[i][j]; for (n = 0; n < 3; n++) q[n] += w[i] * (a[n] * k.dw + b[n] * k.uW + c[n] * k.nW); } Q[j] = q; } return Q; }
function rampF(st, n) { var o = new Float32Array(n * 3), i, j, t, c; for (i = 0; i < n; i++) { t = i / (n - 1) * (st.length - 1); j = Math.min(st.length - 2, Math.floor(t)); t -= j; for (c = 0; c < 3; c++) o[i * 3 + c] = st[j][c] + (st[j + 1][c] - st[j][c]) * t; } return o; }
var WARM = [1, 0.86, 0.62];
/* a thing's own colour under this light */
function nq(k, h) { var q = k.tc[h], c, v, l = k.wl; if (q && l === 0) return q; c = C(h); q = [0, 0, 0]; for (v = 0; v < 3; v++) { q[v] = c[v] * k.M[v] + k.A[v]; if (l > 0) q[v] += (c[v] * WARM[v] + 8 - q[v]) * l; q[v] = q[v] > 255 ? 255 : q[v] | 0; } if (l === 0) k.tc[h] = q; return q; }
var X0 = 0, X1 = W, Y0 = 0, Y1 = H;
function R9(x, y, w, h, q) { var a = Math.max(X0, x), b = Math.min(X1, x + w), c = Math.max(Y0, y), d = Math.min(Y1, y + h), i, j; for (j = c; j < d; j++) for (i = a; i < b; i++) { var n = (j * W + i) * 3; fb[n] = q[0]; fb[n + 1] = q[1]; fb[n + 2] = q[2]; } }
function dot9(x, y, q, a) { x = Math.round(x); y = Math.round(y); if (x < X0 || x >= X1 || y < Y0 || y >= Y1) return; var n = (y * W + x) * 3; if (a === undefined) a = 1; fb[n] += (q[0] - fb[n]) * a; fb[n + 1] += (q[1] - fb[n + 1]) * a; fb[n + 2] += (q[2] - fb[n + 2]) * a; }
/* ---------- sky ---------- */
var CDF = [0.3, 0.7, 2.4, 0.7, 0.2, 0.8, 0.9, 0.3, 0.7, 0.4, 0.2, 2], SO = [0.5, 0.5, 0.5], SUX = 57, SUY = 21, MOX = 66, MOY = 8;
function skyfill(k, S, Q) { var y, x, j, t, a, b, c; for (y = 0; y < 34; y++) { t = clamp(y / 23, 0, 1); t = Math.pow(t, 1.05); if (t < 0.55) { a = Q[0]; b = Q[1]; t /= 0.55; } else { a = Q[1]; b = Q[2]; t = (t - 0.55) / 0.45; } for (c = 0; c < 3; c++) SO[c] = a[c] + (b[c] - a[c]) * t; for (x = 0, j = y * W * 3; x < W; x++, j += 3) { fb[j] = SO[0]; fb[j + 1] = SO[1]; fb[j + 2] = SO[2]; } } }
var UD = new Float64Array(128 * 40), UV9 = new Float64Array(128 * 40), UA = new Float64Array(128 * 40);
function upadd(md, m0, m1, m2, wi, cx, dv, uv, nv) {
  var fl = Math.floor(-cx), f = -cx - fl, x, y, p, p2, q, r, o = 0, e, u, s0 = ((fl % CW) + CW) % CW, h = f < 0.5; for (y = 0; y < CH; y++) { q = y * CW; p = s0; for (x = 0; x < W; x++, o++) { p2 = p + 1 === CW ? 0 : p + 1; e = md[q + p]; e += (md[q + p2] - e) * f; UD[o] += wi * e; if (e > -0.95) { r = q + (h ? p : p2); u = wi * (e + 1); UV9[o] += u * (m0[r] * dv + m1[r] * uv + m2[r] * nv); UA[o] += u; } p = p2; } }
}
function uprow(R, L, M, lf, y) {
  var x, o = y * W, j = o * 3, d, v, f, n; for (x = 0; x < W; x++, j += 3, o++) { d = UD[o] * 1.5; if (d <= 0.02) continue; if (d > 1) d = 1; v = UV9[o] / UA[o]; if (lf > 0) { f = 1 - Math.sqrt((x - L) * (x - L) + (y - M) * (y - M) * 2.4) / 34; if (f > 0) v += f * lf * 0.8; } n = v * 24 | 0; n = n < 0 ? 0 : n > 23 ? 23 : n; n *= 3; fb[j] += (R[n] - fb[j]) * d; fb[j + 1] += (R[n + 1] - fb[j + 1]) * d; fb[j + 2] += (R[n + 2] - fb[j + 2]) * d; }
}
function upper(k, S, Q, lf) {
  var w = S.w, i, m, R = rampF([Q[3], Q[4], Q[4], Q[5], Q[5], Q[6]], 24); k.RI = R; UD.fill(0); UV9.fill(0); UA.fill(0);
  for (i = 0; i < 12; i++) if (w[i] > 0.01) { m = CM[i]; upadd(m.d, m.v[0], m.v[1], m.v[2], w[i], S.cx[i], k.dw, k.uW, k.nW); }
  for (i = 0; i < CH; i++) uprow(R, S.lx, S.ly, lf, i);
}
function starry(k, S) { var i, v = k.nW * k.clr, x, y; if (v < 0.05) return; for (i = 0; i < 46; i++) { x = hsh(i * 7 + 5) * W | 0; y = hsh(i * 5 + 9) * 20 | 0; if (Math.abs(x - MOX) < 8 && Math.abs(y - MOY) < 8) continue; dot9(x, y, C(i % 5 ? '#c4d4fc' : '#fff4d8'), v * (0.4 + 0.4 * hsh(i)) * (0.85 + 0.15 * Math.sin(k.t * 0.7 + i))); } }
function lights9(k, S) { var v = k.sun * (1 - smooth01(S.w[10], 0, 0.5)), x, y, d; if (v > 0.03) { halo(SUX, SUY, 24, S.w[1] > 0.4 ? '#ffb49c' : S.w[2] > 0.4 ? '#fff08c' : '#ffcc74', 0.5 * v); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 5.2 - Math.sqrt(x * x + y * y); if (d > 0) dot9(SUX + x, SUY + y, C('#fffbd0'), Math.min(1, d) * v); } }
  v = k.moon * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.03) { halo(MOX, MOY, 17, '#6c8cd8', 0.36 * v); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 4.6 - Math.sqrt(x * x + y * y); if (d > 0) dot9(MOX + x, MOY + y, C('#fff8e4'), Math.min(1, d) * v); } d = C('#d4d8e0'); dot9(MOX - 2, MOY - 3, d, v * 0.8); dot9(MOX - 3, MOY - 2, d, v); dot9(MOX - 2, MOY - 2, d, v); dot9(MOX - 1, MOY - 2, d, v); dot9(MOX - 3, MOY - 1, d, v); dot9(MOX - 2, MOY - 1, d, v * 0.7); dot9(MOX + 2, MOY, d, v * 0.7); dot9(MOX + 3, MOY, d, v * 0.7); dot9(MOX + 2, MOY + 1, d, v * 0.6); } }
/* rain hangs from the upper deck and bores into the sea */
function shafts(k, S, Q) {
  var x, y, a, m, d = S.dr, e = S.dd, h = S.hl, q = mix(Q[3], Q[4], 0.4), q2 = Q[6], t = k.t, w; if (d + e + h < 0.04) return; for (y = 9; y < 40; y++) for (x = 0; x < W; x++) { w = clamp(Math.round(x - (y - 24) * 0.16), 0, 127); m = 0.55 + 0.9 * (n2(w * 0.32, y * 0.06 - t * 0.5) - 0.3); a = (DIGR[w] * d * 0.72 + DIGD[w] * e * 0.62) * m * clamp((y - 9) / 5, 0, 1) * clamp((41 - y) / 9, 0, 1); if (a > 0.03) dot9(x, y, q, a > 0.85 ? 0.85 : a); if (h > 0.03 && x > 58 && x < 100 && y > 12) { a = h * clamp((w - 60) / 8, 0, 1) * clamp((97 - w) / 8, 0, 1) * clamp((38 - y) / 16, 0, 1) * (n2(w * 0.42, y * 0.05 - t * 0.6) - 0.24) * 1.1; if (a > 0.03) dot9(x, y, q2, a); } }
}
/* valley under the sea: hills, river, one village that never moves */
var VIL = [[41, 44, 4, 0], [46, 43, 3, 1], [51, 44, 4, 2], [56, 43, 3, 0], [44, 47, 4, 2], [49, 48, 4, 1], [54, 47, 4, 0]];
function valley(k, S, Q) {
  var x, y, i, j, a, q0, q1, q2, A = Q[14], B = Q[15], Z = Q[2], WA = Q[10], isl = S.isl, sh = k.shq, wide = isl > 0.02, d, lit, r, wl, sn = S.cov * 0.75, sc = k.sc;
  if (k.gapv < 0.02 && !wide) return; for (y = HY; y < H; y++) for (x = 0; x < W; x++) { if (y > YM[x]) continue; i = y * W + x; if (!wide && GB[i] <= 0) continue; j = i * 3; a = VT[i]; a = a < 0.34 ? 0 : a < 0.6 ? 0.55 : 1; q0 = B[0] + (A[0] - B[0]) * a; q1 = B[1] + (A[1] - B[1]) * a; q2 = B[2] + (A[2] - B[2]) * a; d = VR[i]; if (d < 1 && y > 26) { q0 = WA[0]; q1 = WA[1]; q2 = WA[2]; }
    if (wide) { d = islshade(S, x, y) * isl * 0.42; if (d > 0) { q0 += (sh[0] - q0) * d; q1 += (sh[1] - q1) * d; q2 += (sh[2] - q2) * d; } } a = VH[i]; q0 += (Z[0] - q0) * a; q1 += (Z[1] - q1) * a; q2 += (Z[2] - q2) * a; fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
  village(k);
}
function village(k) {
  var i, d, lit, wl, r;
  lit = 1 - k.dw; wl = nq(k, '#fff4e4'); r = [nq(k, '#f0745c'), nq(k, '#e8945c'), nq(k, '#cc6080')]; for (i = 0; i < 7; i++) { d = VIL[i]; R9(d[0], d[1], d[2], 2, wl); R9(d[0], d[1] - 1, d[2], 1, r[d[3]]); if (d[2] > 3) R9(d[0] + 1, d[1] - 2, d[2] - 2, 1, r[d[3]]); if (lit > 0.1) dot9(d[0] + 1 + (i & 1), d[1], C('#ffd870'), lit); } R9(49, 40, 2, 5, wl); R9(49, 39, 2, 1, r[2]); R9(49, 38, 1, 1, r[2]); if (lit > 0.3) dot9(49, 42, C('#ffd870'), lit);
}
var GLW = [[51, 45, 12, 1], [14, 53, 9, 0.7], [73, 37, 9, 0.8], [44, 35, 7, 0.6], [92, 47, 9, 0.6]];
function below(k, S) { var i, g, v = (k.nW + k.uW * 0.3) * (1 - S.isl * 0.6) * (1 - S.w[4] * 0.5) * (1 - S.ro * 0.4); if (v < 0.05) return; for (i = 0; i < 5; i++) { g = GLW[i]; halo(g[0], g[1], g[2], '#ffa850', 0.4 * g[3] * v * (0.86 + 0.14 * Math.sin(k.t * 0.5 + i * 2))); } }
function peak9(k, S, Q) { var i, p, j, sn = [nq(k, '#ffffff'), nq(k, '#a4bcf0')], rk = [Q[12], Q[13]], a, q0, q1, q2, s, r, Z = Q[2], f = 0.2 + S.w[4] * 0.5 + (S.w[5] + S.w[6] + S.w[8]) * 0.22, cv = S.cov, m = mix(nq(k, '#b4a8c8'), Z, 0.1), m2 = mix(nq(k, '#7c80b4'), Z, 0.1); if (k.nW > 0.01) { sn[0] = mix(sn[0], Q[11], 0.75 * k.nW); sn[1] = mix(sn[1], Q[9], 0.7 * k.nW); } if (k.uW > 0.01) { sn[0] = mix(sn[0], Q[10], 0.5 * k.uW * (1 - S.w[4])); sn[1] = mix(sn[1], Q[8], 0.6 * k.uW); } for (i = 0; i < QP.length; i++) { p = QP[i]; j = p[0] * 3; s = sn[p[1]]; r = p[1] ? m2 : m; a = p[2] * (1 - cv * 0.8); q0 = s[0] + (r[0] - s[0]) * a; q1 = s[1] + (r[1] - s[1]) * a; q2 = s[2] + (r[2] - s[2]) * a; a = clamp(f + p[3] * 0.4, 0, 0.92); fb[j] = q0 + (Z[0] - q0) * a; fb[j + 1] = q1 + (Z[1] - q1) * a; fb[j + 2] = q2 + (Z[2] - q2) * a; } }
function horns(k, S, Q, bs) { var i, p, j, A = k.rk1, B = k.rk2, Z = Q[2], a, h, q0, q1, q2, cv = S.cov, sc = k.sc, f = S.w[4] * 0.45 + (S.w[5] + S.w[6] + S.w[8] + S.w[11]) * 0.16, e; for (i = 0; i < HP.length; i++) { p = HP[i]; if ((p[3] < 34) !== bs) continue; j = p[0] * 3; a = p[1]; q0 = B[0] + (A[0] - B[0]) * a; q1 = B[1] + (A[1] - B[1]) * a; q2 = B[2] + (A[2] - B[2]) * a; if (cv > 0.05) { e = clamp((cv * 1.5 - p[2] * 0.9 - 0.2 + (a - 0.5) * 0.5) * 3, 0, 0.92); q0 += (sc[0] - q0) * e; q1 += (sc[1] - q1) * e; q2 += (sc[2] - q2) * e; } h = clamp((bs ? 0.42 : 0.1) + f + p[2] * p[2] * 0.4, 0, 0.94); fb[j] = q0 + (Z[0] - q0) * h; fb[j + 1] = q1 + (Z[1] - q1) * h; fb[j + 2] = q2 + (Z[2] - q2) * h; } }
function ridge9(k, S, Q) { var i, p, j, A = k.rk1, B = k.rk2, Z = Q[9], a, h, q0, q1, q2, cv = S.cov, sc = k.sc, sc2 = k.sc2, e, f = S.w[4] * 0.6 + (S.w[5] + S.w[6] + S.w[8]) * 0.1; for (i = 0; i < RP.length; i++) { p = RP[i]; j = p[0] * 3; a = p[1]; a = a < 0.3 ? 0 : a < 0.52 ? 0.4 : a < 0.76 ? 0.75 : 1; if (p[3] < 1.2) a = Math.max(a, 0.9); q0 = B[0] + (A[0] - B[0]) * a; q1 = B[1] + (A[1] - B[1]) * a; q2 = B[2] + (A[2] - B[2]) * a; if (cv > 0.05) { e = clamp((cv * 1.6 - 0.75 + p[1] * 0.7 - p[2] * 0.35) * 3, 0, 0.94); h = a > 0.5 ? sc : sc2; q0 += (h[0] - q0) * e; q1 += (h[1] - q1) * e; q2 += (h[2] - q2) * e; } h = clamp(0.04 + f + p[2] * 0.4 * (1 - S.isl * 0.75), 0, 0.94); fb[j] = q0 + (Z[0] - q0) * h; fb[j + 1] = q1 + (Z[1] - q1) * h; fb[j + 2] = q2 + (Z[2] - q2) * h; } }

/* ---------- the crag: ledge, stair, rope rail, station, pine and hut ---------- */
/* left outline of the crag below the ledge, by row; its top, by column */
var LX = [[41, 75], [44, 73], [46, 74], [49, 70], [53, 68], [55, 64], [58, 61], [61, 57], [65, 54]], TPY = [[73, 41], [83, 41], [87, 40], [118, 40], [120, 35], [122, 32], [123, 28], [125, 26], [128, 23]];
function pl(a, v) { var i; for (i = 0; i < a.length - 2 && v > a[i + 1][0]; i++); return a[i][1] + (a[i + 1][1] - a[i][1]) * clamp((v - a[i][0]) / (a[i + 1][0] - a[i][0]), 0, 1); }
function ropeY(x) { var d = 66 - x; return d < 0 ? 30 : 30 + d * 0.15 + d * d * 0.0018; }
var ST = []; (function () { for (var i = 0; i < 12; i++) ST.push([97 - i * 3, 42 + i * 2]); })();
function crag9() {
  var x, y, i, j, u, v, a, b, d, l, t, cs = [], r = rng(913), best, sec, c, e, q; YM = new Float32Array(W).fill(63); CGT = new Uint8Array(CN); CGA = new Float32Array(CN); CGB = new Float32Array(CN); CGC = new Float32Array(CN); CGL = [];
  /* leaning slabs of very different size, each one plane of the rock */
  for (j = -1; j < 7; j++) for (i = -1; i < 9; i++) cs.push([54 + i * 9.4 + (j & 1) * 4 + (r() - 0.5) * 7, 22 + j * 7.6 + (r() - 0.5) * 6, r(), 0.7 + r() * 0.7]);
  for (x = 74; x < W; x++) YM[x] = Math.floor(pl(TPY, x)) + 1;
  for (y = 20; y < H; y++) { l = y < 41 ? 118 : pl(LX, y) + (n2(y * 0.7, 91) - 0.5) * 1.6; for (x = Math.max(0, Math.round(l)); x < W; x++) { t = pl(TPY, x) + (x > 118 ? (n2(x * 0.8, 17) - 0.5) * 2 : 0); if (y < Math.round(t)) continue; i = y * W + x; d = y - Math.round(t); e = x - l;
    best = sec = 1e9; c = null; for (j = 0; j < cs.length; j++) { u = x - cs[j][0] + (y - cs[j][1]) * 0.45; v = (y - cs[j][1]) * 0.72; a = Math.sqrt(u * u + v * v) / cs[j][3]; if (a < best) { sec = best; best = a; c = cs[j]; } else if (a < sec) sec = a; }
    u = (x - c[0] + (y - c[1]) * 0.45) / 7; v = (y - c[1]) / 7; b = sec - best < 0.75 && u + v > -0.2 ? 1 : 0; q = 0.44 + (c[2] - 0.5) * 0.34 - u * 0.16 - v * 0.14 - b * 0.2;
    CGT[i] = 1; CGA[i] = clamp(q + 0.12 * clamp(1 - e / 9, 0, 1) - clamp((y - 48) / 60, 0, 0.2), 0.04, 0.98); CGB[i] = clamp(0.2 + (c[2] - 0.5) * 0.2 - u * 0.2 - b * 0.1 + 0.62 * clamp(1 - e / (6 + c[2] * 12), 0, 1), 0.03, 0.98); CGC[i] = clamp(q - 0.06 + 0.3 * clamp(1 - e / 8, 0, 1) + 0.16 * clamp(1 - d / 6, 0, 1), 0.04, 0.95);
    /* turf on the ledge hangs over the edge in uneven tufts */
    a = 1.6 + n2(x * 0.45, 5) * 2.6; if (x < 119 && d < a) { CGT[i] = 2; q = d < 1 ? 0.96 : 0.72 - d * 0.16 + (n2(x * 0.5, y) - 0.5) * 0.3; CGA[i] = q; CGB[i] = clamp(q - 0.15 + clamp(1 - (x - 74) / 40, 0, 1) * 0.3, 0, 1); CGC[i] = q * 0.9; }
    CGL.push(i); } }
  /* two small ledges low on the right with turf */
  [[106, 51, 13], [84, 58, 11], [119, 46, 9]].forEach(function (z) { for (x = z[0]; x < z[0] + z[2] && x < W; x++) { a = (n2(x * 0.5, z[1]) * 3 | 0) + 1; u = (x - z[0]) / z[2]; if (u < 0.12 || u > 0.88) a = 1; for (j = 0; j < a; j++) { i = (z[1] + j) * W + x; CGT[i] = 2; CGA[i] = CGC[i] = j ? 0.5 : 0.92; CGB[i] = j ? 0.35 : 0.7; } } });
}
/* turf sits on a rock: cover grows on tops first, then on slabs that lie back */
function crag(k, S, Q) {
  var i, n, j, a, t, R = k.RK, G = k.RG, q0, q1, q2, x, y, cov = S.cov, sc = k.sc, s2 = k.sc2, d, wet = S.wet9, wt = Q[10], sh = k.shade, D = k.shq, sl = k.sl, sn = S.stn, tt = k.t, g;
  for (n = 0; n < CGL.length; n++) { i = CGL[n]; j = i * 3; t = CGT[i]; x = i & 127; y = i >> 7; a = CGA[i] * k.dw + CGB[i] * k.uW + CGC[i] * k.nW;
    if (t === 2) { a += Math.sin(x * 0.42 - tt * (1.2 + S.wn * 3.4)) * (0.06 + S.wn * 0.12); g = a * 23 | 0; g = (g < 0 ? 0 : g > 23 ? 23 : g) * 3; q0 = G[g]; q1 = G[g + 1]; q2 = G[g + 2]; } else { g = a * 7.99 | 0; g = (g < 0 ? 0 : g > 7 ? 7 : g) * 3; q0 = R[g]; q1 = R[g + 1]; q2 = R[g + 2]; }
    if (cov > 0.02) { d = clamp((cov * 1.5 - (t === 2 ? 0.1 : 1.5 - CGA[i] * 1.05) - TC9[i] * 0.4) * 4, 0, 1); if (d > 0) { g = a > 0.5 ? sc : s2; q0 += (g[0] - q0) * d; q1 += (g[1] - q1) * d; q2 += (g[2] - q2) * d; } }
    if (wet > 0.04 && t === 1) { d = n2(x * 0.5 + y * 0.08, y * 0.13 - tt * 0.9); d = d > 0.62 ? wet * 0.5 : 0; q0 += (wt[0] - q0) * d - 10 * wet; q1 += (wt[1] - q1) * d - 9 * wet; q2 += (wt[2] - q2) * d - 6 * wet; }
    if (sh > 0.02) { d = cloudshade(S, x, y) * sh * 0.42; q0 += (D[0] - q0) * d; q1 += (D[1] - q1) * d; q2 += (D[2] - q2) * d; }
    fb[j] = q0 < 0 ? 0 : q0; fb[j + 1] = q1 < 0 ? 0 : q1; fb[j + 2] = q2 < 0 ? 0 : q2; }
}
function cloudshade(S, x, y) { var a = (((x - (y - 40) * 0.9 - S.px) % 84) + 84) % 84; return smooth01(a, 0, 9) * (1 - smooth01(a, 34, 46)); }
/* stone steps from the hut down into the cloud, with a rope rail on wooden posts */
function stair(k, S, Q) {
  var i, s, a = k.st3, b = k.st1, d = k.st2, w = nq(k, '#8c5c5c'), rp = k.dw > 0.5 ? nq(k, '#ffdc8c') : mix(nq(k, '#ffdc8c'), k.wt, 0.2), cv = S.cov, p, j, y, x, m = S.wn;
  for (i = 0; i < 12; i++) { s = ST[i]; R9(s[0], s[1], 6, 1, cv > 0.5 ? k.sc : a); R9(s[0], s[1] + 1, 6, 1, i & 1 ? b : d); if (cv > 0.2 && cv <= 0.5) R9(s[0] + (i * 5) % 3, s[1], 3, 1, k.sc); }
  if (S.wet9 > 0.3) for (i = 0; i < 12; i++) { s = ST[i]; p = pn(i * 0.8 - k.t * 2.4, 4, 64); if (p > 0.46) dot9(s[0] + 1 + (i & 1), s[1], k.r1, S.wet9); if (p > 0.4) dot9(s[0] + 1 + (i & 1), s[1] + 1, k.r2, S.wet9); }
  for (i = 0; i < 6; i++) { s = ST[i * 2]; x = s[0] + 5; y = s[1]; R9(x, y - 5, 1, 6, w); if (cv > 0.4) R9(x, y - 6, 1, 1, k.sc);
    if (i < 5) for (j = 1; j < 6; j++) { p = j / 6; dot9(x - j, y - 5 + p * 4 + Math.sin(p * PI) * (1.6 + 0.5 * Math.sin(k.t * 1.6 + i) * Math.min(1, m * 2)), cv > 0.7 ? k.sc : rp); } }
}
/* the rope, and the red car that rides on it */
function ropeline(k, S, Q) { var x, y, i, f, c = CR[5], q = k.str, a, sw = Math.sin(k.t * 2.1) * S.wn * 0.5, ic = S.ic, sn = S.cov > 0.6; for (x = 0; x < 76; x++) { y = ropeY(x) + (x < 66 ? sw * Math.sin(x / 66 * PI) : 0); a = clamp((c[x] - y) * 0.6, 0, 1) * 0.95; if (a <= 0) continue; i = Math.floor(y); f = y - i; dot9(x, i, q, a * (1 - f)); dot9(x, i + 1, q, a * f); if (sn && x < 74) dot9(x, i - 1, k.sc, a); if (sn && x < 74 && f > 0.4) dot9(x, i, k.sc, a * f); else if (ic > 0.3 && x % 5 === 2 && x < 60) { dot9(x, i + 1, k.sc, a); if (x % 2) dot9(x, i + 2, k.sc, a * ic); } } }
function CP(x, y, w, h, q) { var c = CR[5], i, j, m; for (i = x; i < x + w; i++) { if (i < 0 || i >= W) continue; m = i > 60 ? 99 : c[i] + 0.4 + (n2(i * 0.6, 3) - 0.5) * 2; for (j = y; j < y + h; j++) if (j < m) dot9(i, j, q, clamp((m - j) * 0.8, 0, 1)); } }
function cablecar(k, S) {
  var X = Math.round(S.car), Y = Math.round(ropeY(S.car) + Math.sin(k.t * 2.1) * S.wn * 0.4 * Math.sin(clamp(X / 66, 0, 1) * PI)), w = Math.round(Math.sin(k.t * 1.7) * Math.min(1.4, S.wn * 1.3)), r = nq(k, '#f4483c'), r2 = nq(k, '#bc3048'), hi = nq(k, '#ff8464'), cr = nq(k, '#fff0d8'), m = nq(k, '#5c5c84'), l = 1 - k.dw, g = mix(nq(k, '#4c80b0'), '#ffd070', l * 0.95), g2 = mix(nq(k, '#a8dcf0'), '#fff0b0', l * 0.95), c = CR[5][clamp(X, 0, 127)];
  CP(X - 2, Y, 4, 1, m); CP(X - 1, Y + 1, 1, 2, m); X += w;
  CP(X - 4, Y + 3, 8, 1, cr); CP(X - 5, Y + 4, 10, 5, r); CP(X - 4, Y + 9, 8, 1, r2); CP(X - 5, Y + 4, 10, 1, hi); CP(X + 4, Y + 5, 1, 4, r2);
  CP(X - 4, Y + 5, 2, 2, g); CP(X - 1, Y + 5, 2, 2, g); CP(X + 2, Y + 5, 2, 2, g); CP(X - 4, Y + 5, 1, 1, g2); CP(X - 1, Y + 5, 1, 1, g2); CP(X + 2, Y + 5, 1, 1, g2); CP(X - 5, Y + 8, 9, 1, cr);
  if (S.cov > 0.3) { CP(X - 4, Y + 2, 8, 1, k.sc); if (S.cov > 0.75) CP(X - 3, Y + 1, 2, 1, k.sc); } if (S.ic > 0.4) { CP(X - 4, Y + 10, 1, 2, k.sc); CP(X + 1, Y + 10, 1, 1, k.sc); }
  l *= clamp((c - Y - 4) / 4, 0.25, 1); if (l > 0.05) k.G.push([X, Y + 6, 9, '#ffb050', 0.42 * l]);
}
/* where the car is: up, a pause at the ledge, down, a moment inside the cloud. In hail, lightning and storm it is held at the ledge */
var RUN = [1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0];
function ride(k, S, on, fresh) {
  var d, v; if (fresh) { S.car = RUN[on] ? 44 + 1e-9 : 66 - 1e-9; S.cd = 1; S.cw = 1e-9; } if (!RUN[on]) S.cd = 1; if (S.cw > 0) { if (S.cd > 0 && S.car > 60 && !RUN[on]) S.cw = 5; S.cw -= k.dt; S.cv = 0; if (S.cw <= 0) S.cd = -S.cd; return; }
  d = S.cd > 0 ? 66 - S.car : S.car - 14; v = Math.min(5.2, 0.35 + Math.max(0, d) * 0.9) * S.cd; S.cv = near(S.cv, v, k.dt * 3); S.car += S.cv * k.dt; if (d < 0.08 && S.cv * S.cd > 0) { S.car = S.cd > 0 ? 66 - 1e-9 : 14 + 1e-9; S.cw = S.cd > 0 ? 6 : 0.6; }
}
/* the station: a deck on struts, a shingled roof on one side of posts, the wheel, one lamp */
function station(k, S, Q) {
  var w = nq(k, '#b07864'), w2 = nq(k, '#805468'), w3 = nq(k, '#e8b488'), i, s1 = k.sg1, s2 = k.sg2, s3 = k.sg3, sn = S.cov, a, l = Math.max(S.lamp, 1 - k.dw);
  for (i = 0; i < 11; i++) { R9(63 + i, 42 + i, 2, 1, w2); if (i < 6) R9(69 + i, 42 + i, 1, 1, w2); }
  R9(61, 40, 16, 1, sn > 0.5 ? k.sc : w3); R9(61, 41, 15, 1, w); for (i = 62; i < 76; i += 3) R9(i, 41, 1, 1, w2);
  R9(76, 29, 2, 12, w); R9(77, 29, 1, 12, w2); for (i = 0; i < 4; i++) R9(75 - i, 32 - i, 1, 1, w2);
  a = nq(k, '#5c5c84'); disc(74, 30, 2, a); i = S.car * 0.6; R9(74 + Math.round(Math.cos(i) * 1.2), 30 + Math.round(Math.sin(i) * 1.2), 1, 1, nq(k, '#c8c8e0'));
  R9(61, 26, 18, 1, s1); R9(60, 27, 20, 1, s2); R9(60, 28, 20, 1, s3); for (i = 61; i < 79; i += 3) R9(i, 27, 1, 1, s3); if (sn > 0.2) R9(61, 25, 18, 1, k.sc); if (sn > 0.55) { R9(60, 26, 20, 1, k.sc); R9(63, 24, 13, 1, k.sc); }
  R9(79, 29, 1, 1, w2); R9(79, 30, 2, 3, mix(nq(k, '#e8dcc0'), '#fff0a0', l)); if (l > 0.05) k.G.push([79, 31, 13, '#ffb050', 0.42 * l * (1 - 0.7 * k.dw)]);
}
/* the pine: combed by the west wind, its boughs all stream to the right. Rows of [y, from, to] */
var PAD = [[[16, 93, 96], [17, 91, 99], [18, 89, 98], [19, 90, 101], [20, 92, 97]], [[22, 89, 93], [23, 86, 97], [24, 85, 100], [25, 87, 98], [26, 90, 94]], [[28, 87, 91], [29, 84, 95], [30, 83, 97], [31, 85, 93]]], TRK = [[85, 40, 3], [85, 38, 2], [86, 35, 2], [87, 32, 2], [88, 29, 2], [90, 26, 2], [91, 23, 1], [93, 20, 1], [94, 18, 1]];
function pine(k, S) {
  var i, j, p, q, n, x, y, a, b, t = nq(k, '#a86c64'), t2 = nq(k, '#74485c'), g = [nq(k, '#7cd070'), nq(k, '#3ca068'), nq(k, '#1c6c68')], m = S.wn, sn = S.cov, h, o, bo = sn > 0.7 ? 1 : 0;
  for (i = 0; i < TRK.length - 1; i++) { p = TRK[i]; q = TRK[i + 1]; for (y = p[1]; y > q[1]; y--) { x = Math.round(p[0] + (q[0] - p[0]) * (p[1] - y) / (p[1] - q[1])); R9(x, y, p[2], 1, t); if (p[2] > 1) R9(x + p[2] - 1, y, 1, 1, t2); } } R9(83, 40, 7, 1, t2); R9(84, 27, 3, 1, t2); R9(83, 26, 1, 1, t2);
  for (i = 2; i >= 0; i--) { p = PAD[i]; o = Math.sin(k.t * (1 + m * 1.4) - i * 0.9) * (0.35 + m) + m * 0.7; for (j = 0; j < p.length; j++) { q = p[j]; h = (hsh(i * 7 + j * 3) * 1.5 + 0.4) * o; a = Math.round(q[1] + o * 0.5); b = Math.round(q[2] + h + o * 0.5); y = q[0] + (j > 1 ? 0 : 0) + bo * (i === 0 ? 0 : 1);
      for (x = a; x <= b; x++) { n = j === 0 ? 0 : j === p.length - 1 ? 2 : hsh(x * 3 + j * 17 + i * 5) + (b - x < 3 ? 0.3 : 0) + (x - a < 3 && j < 3 ? -0.3 : 0) + j * 0.22 > 0.98 ? 2 : hsh(x * 5 + j * 11 + i) > 0.62 - j * 0.04 && j < 3 ? 0 : 1; R9(x, y, 1, 1, g[n]); if (sn > 0.12 && hsh(x * 7 + i * 3 + j) < sn * [1.5, 0.6, 0.3, 0.05, 0][j]) R9(x, y - (j === 0 && sn > 0.8 ? 1 : 0), 1, j === 0 && sn > 0.8 ? 2 : 1, j > 1 ? k.sc2 : k.sc); } } }
}
/* the hut: field stone, a deep shingled roof, stout chimney; one big window */
function rfL(y) { return Math.round(105 - (y - 19) * 0.7); }
function hut(k, S, Q) {
  var a = nq(k, '#f8ece0'), b = nq(k, '#dcccd4'), d = nq(k, '#a898b8'), x, y, i, l, r, e, s1 = k.sg1, s2 = k.sg2, s3 = k.sg3, s4 = k.sg4, tq = nq(k, '#24a8b0'), td = nq(k, '#187c94'), sc = k.sc, sn = S.cov, w = S.lamp, g, g2, c, p, u, dy, sl = S.slab;
  R9(113, 13, 5, 8, b); R9(113, 13, 2, 8, a); R9(117, 14, 1, 7, d); R9(112, 12, 7, 1, d); R9(114, 16, 2, 1, d); R9(115, 18, 2, 1, d); if (sn > 0.4) R9(112, 11, 7, 1, sc);
  R9(101, 29, 21, 11, a); for (y = 30; y < 40; y += 2) for (x = 101 + (y >> 1) % 2 * 2; x < 122; x += 5) { e = hsh(x * 3 + y); R9(x, y, Math.min(2 + (e * 3 | 0), 122 - x), e > 0.6 ? 2 : 1, e > 0.35 ? b : d); } R9(120, 29, 2, 11, b); R9(121, 31, 1, 9, d); R9(101, 39, 21, 1, d);
  for (y = 19; y < 30; y++) { l = rfL(y); r = 119 + Math.round((y - 19) * 0.55); for (x = l; x <= r; x++) { e = (x + (y >> 1) % 2 * 2) % 4; R9(x, y, 1, 1, y === 19 ? s4 : y === 29 ? s3 : y & 1 ? (e === 0 ? s3 : s2) : e === 1 ? s4 : s1); } }
  R9(98, 30, 26, 1, nq(k, '#6c5878'));
  /* small dormer */
  R9(108, 22, 5, 1, s3); R9(107, 23, 7, 1, s4); R9(108, 24, 5, 4, a); R9(109, 24, 3, 3, mix(nq(k, '#6ca4cc'), '#ffd070', S.loft));
  /* snow on the roof; every now and then a slab of it lets go */
  if (sn > 0.03) for (y = 18; y < 30; y++) { l = rfL(Math.max(19, y)); r = 119 + Math.round((Math.max(19, y) - 19) * 0.55); for (x = l; x <= r; x++) { if (x > 106 && x < 114 && y > 22 && y < 28) continue; if (x > 112 && x < 118 && y < 20) continue; p = sn * 1.55 - hsh(x * 0.31 + 4) * 0.12 - (y - 18) * 0.045 - (sn < 0.7 ? n2(x * 0.5, y * 0.5) * 0.45 : 0); u = x < 107 + (y % 3) ? sl : 0; if (u > 0 && u < 1 && y - 18 < u * 13) continue; if (u >= 1 && y - 18 > (u - 1) * 13 - n2(x * 0.7, 2) * 2) continue; if (p > 0.1) R9(x, y, 1, 1, y > 27 || x === r || p < 0.2 ? k.sc2 : sc); } }
  if (S.slq > 0 && S.slq < 4 && sn > 0.03) { p = S.slq; if (p > 0.5 && p < 1.5) { y = 29 + (p - 0.5) * (p - 0.5) * 16; for (i = 0; i < 9; i++) R9(98 + i, Math.round(y + n2(i * 0.6, 7) * 3), 1, 2 + (i % 3), sc); } if (p > 1.1 && p < 3) { u = (p - 1.1) / 1.9; for (i = 0; i < 26; i++) dot9(102 + (hsh(i) - 0.5) * (9 + u * 14), 40 - hsh(i * 3) * 6 * Math.sin(u * PI), sc, (1 - u) * 0.9); } }
  /* door, window, shutters */
  R9(103, 32, 6, 8, td); R9(104, 33, 4, 7, tq); R9(105, 33, 1, 7, td); R9(107, 36, 1, 1, nq(k, '#ffe89c')); R9(103, 31, 6, 1, d); R9(102, 40, 8, 1, k.st3);
  R9(111, 31, 9, 7, tq); R9(112, 32, 7, 5, td); g = mix(nq(k, '#6ca4cc'), '#ffc85c', Math.min(1, w)); g2 = mix(nq(k, '#b8e0f0'), '#fff0b0', Math.min(1, w)); R9(113, 32, 5, 5, g); R9(113, 32, 2, 2, g2); R9(115, 32, 1, 5, td); R9(113, 34, 5, 1, td);
  R9(112, 38, 7, 1, sn > 0.5 ? sc : nq(k, '#a85c60')); if (sn < 0.5) for (i = 0; i < 7; i++) { R9(112 + i, 37, 1, 1, nq(k, i % 3 === 1 ? '#fc5c70' : i % 3 ? '#3c9c60' : '#ff98a0')); }
}
/* smoke leans with the wind in one torn thread */
function smoke(k, S, Q) { var i, v = S.smk, p, x, y, q = mix(k.wt, Q[2], 0.35), a, m = S.wn, h; if (v < 0.05) return; for (i = 0; i < 26; i++) { p = (k.t * (0.045 + m * 0.05) + i / 26) % 1; x = 115 + p * (3 + m * 26) + Math.sin(p * 9 - k.t * 0.7) * p * 2; y = 11 - p * (13 - Math.min(1, m) * 6) + Math.sin(p * 13 - k.t) * p * m; a = v * 0.7 * Math.min(1, p * 9) * (1 - p); h = p < 0.25 ? 1 : 2; dot9(x, y, q, a); dot9(x + 1, y, q, a * 0.8); if (h > 1) { dot9(x + (i & 1 ? 2 : -1), y - 1, q, a * 0.6); dot9(x, y + 1, q, a * 0.5); } } }
/* a spring leaves the rock under the hut; rain swells it, frost stops it */
function spring(k, S, Q) {
  var y, p, v = S.drp, fz = clamp(S.ic * 1.3 - 0.35, 0, 1), q = Q[11], q2 = Q[9], x, i, w = 2 + Math.round(v * 2), t = k.t * (4.2 + v * 2); if (fz > 0.6) { for (y = 44; y < 60; y++) { x = 100 + (y > 50 ? 1 : 0); R9(x, y, y < 47 ? 1 : 3 - (y % 5 === 0 ? 1 : 0), 1, y % 4 ? k.sc2 : k.sc); R9(x, y, 1, 1, k.wt); } return; }
  for (y = 44; y < 61; y++) { x = 100 + (y > 50 ? 1 : 0); for (i = 0; i < w; i++) { p = pn(y * 0.34 - t * 0.4 + i * 7, i * 3, 64); if (p > 0.34 - v * 0.2) dot9(x + i, y, p > 0.56 ? q : q2, 0.92); } } R9(99, 43, 4, 1, nq(k, '#54587c'));
}
/* downpour and storm: water leaves every edge of the crag in broken threads */
var SPO = [[121, 38, 63], [91, 43, 47], [94, 51, 63], [114, 52, 63], [74, 43, 63], [87, 60, 63], [125, 48, 63], [70, 50, 62]];
function spouts(k, S, Q) { var v = S.drp, i, y, p, s; if (v < 0.5) return; v = (v - 0.5) * 2; for (i = 0; i < SPO.length; i++) { s = SPO[i]; for (y = s[1]; y < s[2]; y++) { p = pn(y * 0.4 - k.t * 4.4 + i * 9, i, 64); if (p > 0.52 - v * 0.3) { dot9(s[0], y, p > 0.6 ? k.r1 : k.r2, 0.9 * v); if (p > 0.5) dot9(s[0] + 1, y, k.r2, 0.7 * v); } } } }
function eaves(k, S) { var v = S.drp, i, p, y, x; if (v < 0.04) return; for (i = 0; i < 5; i++) { x = [98, 123, 60, 79, 109][i]; if (i > 1 && v < 0.5) continue; for (y = i === 2 || i === 3 ? 29 : 31; y < (i === 2 ? 56 : 40); y++) { p = pn(y * 0.42 - k.t * 5 + i * 9, i, 64); if (p > 0.5 - v * 0.24) { dot9(x, y, p > 0.66 ? k.r1 : k.r2, 0.9); if (v > 0.6 && i < 2) dot9(x + 1, y, k.r2, 0.7); } } } if (v > 0.3) for (i = 0; i < 2; i++) { p = (k.t * 2.2 + i * 0.5) % 1; dot9((i ? 123 : 98) - 1 - p * 2, 39 - Math.sin(p * PI) * 2, k.r1, 0.8 * v); dot9((i ? 123 : 98) + 1 + p * 2, 39 - Math.sin(p * PI) * 2, k.r1, 0.8 * v); } }
var ICX = [98, 100, 103, 110, 113, 119, 123, 61, 64, 69, 73, 63, 67, 71], ICL = [4, 2, 3, 2, 1, 3, 4, 3, 2, 1, 3, 2, 4, 3];
function icicles(k, S) { var i, v = S.ic, l, j; if (v < 0.05) return; for (i = 0; i < 14; i++) { l = Math.round(v * ICL[i]); for (j = 0; j < l; j++) R9(ICX[i], (i < 7 ? 31 : i < 11 ? 29 : 42) + j, 1, 1, j ? k.sc2 : k.wt); } }
/* hailstones lie on the ledge, on the treads and in the turf */
function stones(k, S) { var i, v = S.stn, x, y, s; if (v < 0.03) return; for (i = 0; i < 74; i++) { if (hsh(i * 3 + 9) > v) continue; if (i < 34) { s = ST[i % 12]; x = s[0] + hsh(i * 7 + 2) * 4; y = s[1] - 1; } else if (i < 60) { x = 75 + hsh(i * 7) * 48; y = 39 + hsh(i * 11) * 2; } else { x = 61 + hsh(i * 7) * 13; y = 39; } R9(x | 0, y | 0, 2, 1, k.wt); if (i % 3 === 0) R9((x | 0), (y | 0) + 1, 3, 1, k.sc2); } }

/* ---------- what falls ---------- */
var RATE = [0, 0, 0, 0, 0, 0.34, 0.95, 0.34, 0.42, 0.46, 0, 0.7], KIND = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, -1, 5], SLN = [0.18, 0.03, 0.14, 0.22, 0.3, 0.9], VEL = [64, 104, 74, 50, 6.4, 92];
/* rain that falls into the sea of cloud simply goes under; it splashes only on roof, ledge, steps and rock */
function land9(X) { var r = Math.random(); if (X > 98 && X < 124 && r < 0.6) return [X < 105 ? 19 + (105 - X) / 0.7 : 19 + r * 12, 1]; if (X > 74) return r < 0.7 ? [pl(TPY, X) - 0.5, 1] : [44 + Math.random() * 16, 1]; if (X > 60 && r < 0.6) return [25, 1]; return [36 + Math.random() * 26, 0]; }
function pick9(S, q, warm) { var r = Math.random(), z = 0, m, L, X; q.k = -1; for (m = 0; m < 6; m++) { z += S.I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.8; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = SLN[q.k]; X = Math.random() * 128; L = land9(X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3); if (q.y > q.l) q.y = q.l - 1; }
function fall(k, S, fresh) {
  var i, j, q, n = 160, A = S.dp, I = S.I, to, L, x, y, c1 = k.r1, c2 = k.r2, cs = k.wt, f, sum = 0;
  for (i = 0; i < 6; i++) { to = KIND[S.on] === i && S.ct > 2.8 ? RATE[S.on] : 0; I[i] = to > I[i] ? Math.min(to, I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to, I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (fresh) { for (i = 0; i < 6; i++) I[i] = KIND[S.on] === i ? RATE[S.on] : 0; for (i = 0; i < n; i++) { A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.1, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); pick9(S, A[i], 1); } }
  if (sum < 0.003 && !S.live) return; S.live = false;
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick9(S, q, 0); continue; } S.live = true;
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -14; if (q.b > 5) { q.k = -1; continue; } } dot9(q.x, q.y - 1, cs); dot9(q.x + 1, q.y - 1, cs); dot9(q.x, q.y, cs); dot9(q.x + 1, q.y, c2); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2 && q.g) { q.b = 1; q.vy = -16 - Math.random() * 12; q.s = Math.random() * 14 - 6; if (q.l < 32) { q.l = 39.5; q.s = q.x < 113 ? -6 - Math.random() * 7 : 5; } else if (q.x > 66 && q.x < 100 && q.l < 43) { q.l += 6 + Math.random() * 12; q.s = -4 - Math.random() * 5; } continue; } if (q.k !== 4 && q.g && S.sp.length < 40) S.sp.push([q.x, q.l, 0.01]); pick9(S, q, 0); continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); dot9(x, y, cs); if (q.f === 1) { dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); } continue; } if (q.k === 2) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); continue; }
    if (q.k === 3) { if (i & 1) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, c2); } else for (j = 0; j < 3; j++) dot9(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = (q.k === 1 ? 9 : q.k === 5 ? 6 : 4) - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) dot9(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.5 : 0.85) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; f = q[2]; if (f > 1) { S.sp.splice(i, 1); continue; } dot9(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); dot9(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* storm: torn cloud off the breaking waves drives across the terrace */
function drive(k, S, Q) { var v = S.w[11], x, y, j, a, b, t = k.t, q = Q[10]; if (v < 0.05) return; for (y = 22; y < H; y++) for (x = 40, j = (y * W + 40) * 3; x < W; x++, j += 3) { b = n2((x - y * 0.7) * 0.07 - t * 1.5, y * 0.2 + t * 0.2) * 0.65 + n2((x - y) * 0.2 - t * 2.6, y * 0.4 + 7) * 0.35; a = clamp((b - 0.56) * 4, 0, 0.62) * v * clamp((x - 40) / 16, 0, 1) * clamp((116 - x) / 40, 0, 1) * clamp((y - 20) / 24, 0, 1); if (a < 0.03) continue; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } }
var RQ = null;
function rainbow(k, S) { var a = S.bw, x, y, d; if (a < 0.02) return; if (!RQ) RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 3; y < 40; y++) for (x = 20; x < W; x++) { d = Math.sqrt((x - 66) * (x - 66) + (y - 46) * (y - 46)); if (d < 42 && d >= 35) dot9(x, y, RQ[Math.min(5, (42 - d) / 7 * 6 | 0)], 0.56 * a * Math.min(1, (42 - d) * 1.2, (d - 34.4) * 1.2)); } }

/* ---------- the clockwork ---------- */
var K9 = { cov: [0, 0, 0, 0, 0, 0, 0, 0.08, 0.45, 1, 0, 0], wet9: [0, 0, 0, 0, 0, 0.5, 1, 0, 0.35, 0, 0, 0.7], wn: [0.16, 0.24, 0.95, 0.12, 0.03, 0.12, 0.06, 0.3, 0.24, 0.06, 0.05, 1.25], ic: [0, 0, 0, 0, 0, 0, 0, 0, 0.8, 1, 0, 0], smk: [0.8, 0.8, 0.8, 1, 0.7, 1, 0.7, 0.8, 1, 1, 0.9, 0.8], drp: [0, 0, 0, 0, 0, 0.42, 1, 0, 0.3, 0, 0, 0.75], lmp: [0.12, 0.12, 0.12, 0.5, 0.9, 0.9, 1, 0.4, 0.9, 0.7, 0.5, 1],
  lv: [2, 3, 0.5, 0, -4, 0.6, 1.4, 1, 0.6, -1.2, 0.8, -2.5], ca9: [0.6, 0.6, 0.75, 1.05, 0.55, 1, 0.8, 0.9, 1, 0.7, 0.75, 0.9], ro: [0, 0, 0.42, 0, 0, 0.2, 0.36, 0.1, 0.28, 0, 0, 1], gap: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.55, 0], isl: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], dr: [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], dd: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], hl: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], spr: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0.7], fal: [0.7, 0.45, 0.85, 1, 1.3, 0.85, 0.95, 0.8, 0.9, 0.95, 0.7, 1.4], tide: [0, 1.5, 0, 0, -27, 0, 1.5, 0, 0, -1, 0, -2], clr: [1, 0.8, 1, 0, 0, 0, 0, 0.75, 0, 0, 0.8, 0], shd: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], glo: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
var RT9 = { cov: [0.085, 3], wet9: [0.1, 4], wn: [0.13, 0], ic: [0.09, 5], smk: [0.12, 0], drp: [0.12, 4], lv: [1.1, 0], ca9: [0.08, 0], ro: [0.12, 0], gap: [0.14, 0], isl: [0.12, 0], dr: [0.14, 2], dd: [0.14, 2], hl: [0.14, 2], spr: [0.14, 1], fal: [0.12, 0], tide: [2.4, 0], glo: [0.12, 2] }, RTK = Object.keys(RT9);
function clock(k, S, on, fresh) {
  var i, e = 1 - Math.exp(-k.dt * 0.5), w = S.w, dt = k.dt, v, z = 0, r, n, td; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; if (w[i] < 0.0015 && i !== on) w[i] = 0; z += w[i]; } for (i = 0; i < 12; i++) w[i] /= z;
  td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2; S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el;
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  for (i = 0; i < RTK.length; i++) { n = RTK[i]; r = RT9[n]; v = K9[n][on]; if (fresh) S[n] = v; else if (S.ct > r[1]) S[n] = near(S[n], v, r[0] * dt); }
  S.ro9 = Math.min(1, S.ro * 1.3);
  v = on === 7 ? 1 : 0; if (fresh) S.stn = v; else if (S.ct > (v ? 5 : 1.5)) S.stn = near(S.stn, v, 0.11 * dt); v = on === 4 ? 1 : 0; if (fresh) S.fg = v; else S.fg = near(S.fg, v, 0.12 * dt); v = td > 0 ? 1 : K9.lmp[on]; if (fresh) S.lamp = v; else if (S.ct > 2 || td > 0) S.lamp = near(S.lamp, v, 0.3 * dt); v = td === 2 || td === 1 && on > 3 ? 0.9 : 0; if (fresh) S.loft = v; else S.loft = near(S.loft, v, 0.3 * dt);
  z = 0.75 + S.wn * 3.2; for (i = 0; i < 8; i++) S.sx[i] += dt * z * [0.35, 0.5, 0.8, 1.2, 1.7, 2.3, 2.9, 3.6][i]; for (i = 0; i < 3; i++) S.ix[i] += dt * ISP[i] * (0.8 + S.wn); S.ft += dt * (1 + S.wn * 0.7); S.px += dt * 5; if (S.px > 200) S.px -= 84;
  for (i = 0; i < 12; i++) S.cx[i] += dt * CDF[i];
  /* the gap in the sea opens and closes; the ring of light comes and goes */
  S.cy += dt; v = smooth01(Math.sin(S.cy * 0.21 + 0.6), -0.75, 0.1); k.gapv = S.gap * v; k.glo = S.glo * k.dw * smooth01(Math.sin(S.cy * 0.26 + 0.4), -0.5, 0.4);
  /* roof snow: a slab lets go, then the roof whitens again */
  if (S.slt > 0 || (on === 9 || on === 8) && S.cov > 0.4) { S.slt += dt; if (S.slt > 24) S.slt = 1e-9; } else S.slt = 1e-9; v = S.slt - 6; S.slab = v < 0 ? 1e-9 : v < 1.1 ? v / 1.1 * 0.999 : v < 3 ? 1 : Math.min(2, 1 + (v - 3) / 11); if (S.slab >= 2) S.slab = 1e-9; S.slq = v; 
  k.sl = smooth01(w[8], 0.02, 0.6); k.clr = 0; k.shade = 0; for (i = 0; i < 12; i++) { k.clr += w[i] * K9.clr[i]; k.shade += w[i] * K9.shd[i]; } k.shade *= 1 - 0.4 * k.nW; k.sun = k.uW * k.clr; k.moon = k.nW * Math.max(0, k.clr - w[10] * 0.8);
  k.path9 = k.uW * clamp(k.clr * 1.1, 0, 1); k.pathN = k.nW * clamp(k.clr + w[3] * 0.25 + w[9] * 0.45 + w[4] * 0.2, 0, 1); k.back = k.uW * (0.4 + 0.6 * k.clr);
}
var MU9 = [1, 0.79, 0.72], MN9 = [0.52, 0.6, 0.82], AU9 = [8, 6, 16], AN9 = [16, 22, 38], DUL = [0, 0, 0, 0.08, 0.2, 0.2, 0.28, 0, 0.24, 0.06, 0.03, 0.26];
var RKD = ['#58649c', '#6c7cb0', '#8890bc', '#a4a8c8', '#c4c0d4', '#e0d8e0'].map(C), RKU = ['#40386c', '#58467c', '#805c84', '#b8747c', '#e89c78', '#ffcc94'].map(C), RKN = ['#1e2858', '#2c3a74', '#40528c', '#5870a8', '#7c94c8', '#a8c0ec'].map(C);
function palette9(k, S, Q) {
  var i, j, w = S.w, dull = 0, d = k.dw, u = k.uW, n = k.nW, a, b, g = w[6] * 0.5 + w[11] * 0.6 + w[5] * 0.25 + w[8] * 0.2; for (i = 0; i < 12; i++) dull += w[i] * DUL[i]; k.tc = {}; k.wl = 0; k.G = []; k.M = [0.5, 0.5, 0.5]; k.A = [0.5, 0.5, 0.5]; k.RT = null; k.hz9 = Q[2];
  for (i = 0; i < 3; i++) { k.M[i] = (d + MU9[i] * u + MN9[i] * n) * (1 - dull) * (1 - 0.12 * g); k.A[i] = AU9[i] * u + AN9[i] * n + (Q[4][i] * 0.5 + Q[2][i] * 0.42) * dull; }
  k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe6dc', '#ccdcfa'), Q[2], w[8] * 0.45); k.sc2 = mix(T3(k, '#dce6fa', '#d4b4cc', '#94a8dc'), Q[4], w[8] * 0.35); k.shq = mix(T3(k, '#4c60a8', '#4c4888', '#182458'), Q[13], 0.35); k.st1 = nq(k, '#ecdcd8'); k.st2 = nq(k, '#a494b8'); k.st3 = nq(k, '#fff4e4'); k.str = mix(nq(k, '#50548c'), T3(k, '#50548c', '#503c6c', '#a8b8e4'), 0.7); k.gq = mix(mix('#fff0c4', '#ffe8d8', u), '#e8e4ff', n); k.r1 = mix(nq(k, '#f4faff'), k.wt, 0.4); k.r2 = mix(nq(k, '#c4d4f0'), Q[5], 0.35); k.RG = rampF([mix(Q[18], Q[13], 0.2), Q[18], Q[17], Q[17], Q[16], mix(Q[16], k.wt, 0.2)], 24);
  g = n * 0.7; k.sg1 = mix(nq(k, '#ffcc60'), '#9ca4d8', g); k.sg2 = mix(nq(k, '#f4a848'), '#7c84c0', g); k.sg3 = mix(nq(k, '#c87850'), '#54588f', g); k.sg4 = mix(nq(k, '#ffeca0'), '#ccd4f8', g);
  /* rock takes the air's colour: lilac by day, burnt rose at dusk, blue at night */
  b = []; g = clamp(dull * 1.1 + 0.08, 0, 0.36); for (j = 0; j < 6; j++) { a = [0.5, 0.5, 0.5]; for (i = 0; i < 3; i++) { a[i] = RKD[j][i] * d + RKU[j][i] * u + RKN[j][i] * n; a[i] += (Q[8 + Math.min(3, j >> 1)][i] - a[i]) * g; } b[j] = a; } k.RK = rampF(b, 8); k.rk1 = mix(b[3], Q[12], 0.12); k.rk2 = mix(b[0], Q[13], 0.2);
}
/* flashes come from a fixed list: in the tower and, further off, down inside the sea */
var FP = [[56, 9, 5.4], [26, 46, 6.6], [46, 17, 6], [62, 7, 7.2], [50, 40, 5.6], [40, 20, 6.4], [56, 13, 6.2]], FS = [[34, 7], [26, 40], [84, 10], [50, 34], [62, 6]];
function flash(k, S, on) {
  var w = S.w, p, lf; S.lnx -= k.dt; if (S.lnx < 0 && (on === 11 && w[11] > 0.8)) { S.li++; p = FP[S.li % 7]; S.lt = 1; S.lnx = p[2]; if (on === 11) { p = FS[S.li % 5]; S.lnx = 6.5; } S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.6);
  lf = Math.pow(Math.sin(S.lt * PI), 2) * (w[11] * 0.7); if (lf < 0.004) lf = 0; S.lfl = lf; S.lsea = S.ly > 27 ? lf : 0; S.lsky = S.ly > 27 ? 0 : lf;
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'seaofclouds', x0: 0, x1: 128, y1: 34, top: 1, base: 16, ground: 23, size: 'wide', free: [34, 76], light: -1, from: -1, haze: 0.3 })); STORMF.step(sf, w[10], k.t);
  if (sf.flash > lf) { lf = S.lfl = S.lsea = sf.flash; S.lsky = 0; S.lx = sf.fx; S.ly = 40; } /* the sea below answers the storm */
  if (on > 4 && on < 9) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.dw < 0.6) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 6) S.bt = 0; S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > 78) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 5 ? 0.17 : on < 2 && k.dw > 0.6 ? -0.1 : -0.3), 0, 1); return lf;
}
var LM = new Uint8Array(CN), LB = new Float32Array(CN * 3);
function rimmask() { var i, j, n = 63 * W; for (i = 12 * W, j = i * 3; i < n; i++, j += 3) LM[i] = Math.abs(fb[j] - LB[j]) + Math.abs(fb[j + 1] - LB[j + 1]) + Math.abs(fb[j + 2] - LB[j + 2]) > 34 ? 1 : 0; }
function rimlight(q, r) { var x, y, i, j; for (y = 13; y < 62; y++) for (x = 50; x < W - 1; x++) { i = y * W + x; if (!LM[i] || LM[i - 1] || !LM[i + 1]) continue; j = i * 3; fb[j] += (q[0] - fb[j]) * r; fb[j + 1] += (q[1] - fb[j + 1]) * r; fb[j + 2] += (q[2] - fb[j + 2]) * r; } }
/* the snow peak throws its long pointed shadow over the sea, away from the morning sun */
function peakshade(k, S) { var v = k.dw * (S.w[0] + S.w[2] * 0.7 + S.w[7] * 0.6), q, x, y, u, a; if (v < 0.03) return; q = C('#4c74c4'); for (y = 24; y < 38; y++) for (x = 22; x < 74; x++) { u = (x - 22) / 50; a = (1 - u) * 5.4 - Math.abs(y - 29 - u * 3.4 + Math.sin(x * 0.4 + k.t * 0.3) * 0.5); if (a > 0) dot9(x, y, q, Math.min(1, a * 0.8) * 0.3 * v * (1 - u * 0.4) * clamp((x - 22) / 10, 0, 1)); } }
/* a ring of pale colours on the cloud, straight opposite the sun */
var GLC = null;
function glory(k, S) { var v = k.glo, x, y, d, n, a; if (v < 0.03) return; if (!GLC) GLC = ['#fffce8', '#a0c8ff', '#a8f4d8', '#fff0a0', '#ff9c90'].map(C); for (y = 29; y < 56; y++) for (x = 34; x < 66; x++) { d = Math.sqrt((x - 50) * (x - 50) + (y - 42) * (y - 42) * 1.3); if (d > 11.5) continue; n = d < 3 ? 0 : d < 5.2 ? 1 : d < 7 ? 2 : d < 8.6 ? 3 : 4; a = (n ? 0.4 : 0.5) * clamp(0.35 + n2((x - S.sx[5]) * 0.12, y * 0.34) * 1.2, 0.2, 1.1) * clamp((11.5 - d) * 0.45, 0, 1); dot9(x, y, GLC[n], v * a); } }
/* clear nights: a slow falling star, one every eighteen seconds */
function meteor(k, S) { var v = k.nW * (S.w[0] + S.w[2]), p = (S.cy % 18) / 1.6, i, x, y, n; if (v < 0.3 || p > 1) return; n = Math.floor(S.cy / 18) % 3; x = [34, 74, 52][n] + p * 24; y = [3, 2, 5][n] + p * 9; for (i = 0; i < 9; i++) dot9(x - i * 1, y - i * 0.375, C('#f0f4ff'), v * Math.sin(p * PI) * (1 - i / 9)); }
function seascape(k, S, Q) {
  fb.set(S.kb); valley(k, S, Q); searamps(k, S, Q, 0); crests(k, S, 0);
  sealayer(k, S, Q, 0); sealayer(k, S, Q, 1); peak9(k, S, Q); islands(k, S, Q, 0); horns(k, S, Q, true); sealayer(k, S, Q, 2); sealayer(k, S, Q, 3); horns(k, S, Q, false); peakshade(k, S); islands(k, S, Q, 1); spray(k, S, Q, 3); sealayer(k, S, Q, 4); spray(k, S, Q, 4); shafts(k, S, Q); S.kf.set(fb);
}
/* the near sea is drawn with the sky, so that no frame carries everything */
function nearsea(k, S, Q) {
  fb.set(S.kf); searamps(k, S, Q, 5); crests(k, S, 5); ridge9(k, S, Q); pour(k, S, Q); islands(k, S, Q, 2); sealayer(k, S, Q, 5); spray(k, S, Q, 5); sealayer(k, S, Q, 6); glory(k, S); below(k, S); S.kc.set(fb);
}
/* the swell nearest to us washes over the foot of the crag; in fog three more follow it and the hut goes under to its eaves */
function lap(k, S, Q) {
  var c = CR[7], x, i, h = SEA[7].h[0], a, b, sx = S.sx[7], v = clamp((-S.tide - 3) / 24, 0, 1); for (x = 0; x < W; x++) c[x] += (pn((x - sx) * 0.2, k.t * 0.25, 64) - 0.5) * 1.8 + (v > 0 ? v * (n2((x - sx) * 0.12, 5 + k.t * 0.05) - 0.5) * 7 : 0); sealayer(k, S, Q, 7);
  if (v > 0) for (i = 1; i < 4; i++) { S.sx[7] = sx * (1 + i * 0.16) + i * 71; for (x = 0; x < W; x++) { a = ((Math.floor(x - S.sx[7]) % SW) + SW) % SW; b = (n2((x - S.sx[7]) * 0.06, i * 7) - 0.5) * 5 + (pn((x - S.sx[7]) * 0.24, i * 3 + k.t * 0.2, 64) - 0.5) * 1.4; c[x] = Math.max(c[x] + 2.5, 64 - v * (26 - i * 6.6) * (0.5 + 0.5 * smooth01(x, i * 9 - 20, 118 + i * 6)) + 3 + (1 - v) * 9 - h[a] * 7 + b); } sealayer(k, S, Q, 7); } S.sx[7] = sx;
}
function skyscape(k, S, Q, on, lf) { skyfill(k, S, Q); starry(k, S); meteor(k, S); lights9(k, S); upper(k, S, Q, S.w[11] > 0.3 ? S.lsky : 0); if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null); rainbow(k, S); }
/* everything that stands on the crag, back to front, then the swell that washes over its foot */
function ashore(k, S, Q, lf) {
  var v; ropeline(k, S, Q); cablecar(k, S); LB.set(S.kc); crag(k, S, Q); spring(k, S, Q); spouts(k, S, Q); stair(k, S, Q); station(k, S, Q); smoke(k, S, Q); hut(k, S, Q); pine(k, S); eaves(k, S); icicles(k, S); stones(k, S);
  v = Math.max(k.sun, k.moon * 0.6); if (v > 0.03 || lf > 0.03) { rimmask(); if (v > 0.03) rimlight(k.sun > 0.02 ? C('#ffe08c') : C('#c8dcff'), (k.sun > 0.02 ? 0.72 : 0.42) * Math.min(1, v * 1.4)); if (lf > 0.03) rimlight(k.gq, 0.85 * lf); }
}
function fields(on) { var S = { on: on, w: new Float64Array(12), v: new Float64Array(12), ct: 99, el: 0.5, I: new Float64Array(6), dp: [], sp: [], cx: new Float64Array(12), sx: new Float64Array(8), ix: new Float64Array(3), car: 44.5, cv: 1e-9, cd: 1, cw: 1e-9, cy: 0.5, slt: 1e-9, slab: 1e-9, slq: 1e-9, stn: 1e-9, fg: 1e-9, lamp: 1e-9, loft: 1e-9, ro9: 1e-9, ft: 0.5, px: 70.5, lt: 1e-9, lnx: 2.5, li: 0, lx: 80.5, ly: 12.5, lfl: 1e-9, lsea: 1e-9, lsky: 1e-9, wet: 1e-9, bt: -1 - 1e-9, bw: 1e-9, fr: 0, live: true, RI: null, kb: new Float32Array(CN * 3), kc: new Float32Array(CN * 3), kf: new Float32Array(CN * 3) }, i; for (i = 0; i < RTK.length; i++) S[RTK[i]] = 1e-9; for (i = 0; i < 8; i++) S.sx[i] = i * 37.3; for (i = 0; i < 3; i++) S.ix[i] = [10.5, 4.5, -8.5][i]; return S; }
W3.add({ id: 'seaofclouds', name: 'Sea of Clouds', how: 'High on a crag above the weather stand a stone hut, a pine combed by the wind and the station of a red cable car; below lies a white ocean of cloud whose swells roll in, wash over the lowest steps of the stair and pour over a saddle in slow falls. The empty car rises out of the cloud, docks and sinks back. Clear: a gap opens on a valley and village. Partly: islands of cloud, their shadows crossing the crag. Windy: spray flies and a ring of colours stands on the cloud. Cloudy: a second ceiling closes. Fog: the sea rises to the roof of the hut. Rain and downpour bore shafts into it. Snow slides from the roof. Lightning glows in a far tower and down inside the sea. Storm: waves of cloud burst over the station. At dusk the sea burns in other colours every time; at night the moon lays a road on it and village lights glow through from below',
  ev: [
    { id: 'geese', mean: 520, dur: 18, night: true, ok: function (q) { return !q.storm; }, start: function (e) { e.b = []; for (var i = 0; i < 6; i++) e.b.push([Math.abs(i - 2) * 5 + rR(-1, 1), (i - 2) * 1.6 + rR(-0.5, 0.5), rR(0, 6)]); }, draw: function (e, q) { e.b.forEach(function (b) { var x = Math.round(-10 + e.p * 170 - b[0]), y = Math.round(25 + b[1] - e.p * 5), s = Math.sin(e.tt * 5 + b[2]), c = q.night ? '#c4d0f8' : q.dusk ? '#5c4470' : '#4c5c90', d = s > 0.3 ? -1 : s < -0.3 ? 1 : 0; er(x - 1, y, 3, 1, c); er(x - 2, y + d, 2, 1, c); ep(x + 2, y, c, 0.8); }); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.soc9, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S, i, w, Q, lf, v; place(); skies9(); sea9();
    if (fresh) { S = c.st.soc9 = fields(on); S.el = k.el; S.w[on] = S.v[on] = 1; }
    if (S.on !== on) { S.on = on; S.ct = 0; } S.ct += k.dt; S.fr++;
    clock(k, S, on, fresh); w = S.w; Q = tints(k, w); palette9(k, S, Q); lf = flash(k, S, on); ride(k, S, on, fresh);
    /* sky one frame, sea the next */
    k.RI = S.RI; if (fresh || S.fr & 1) { skyscape(k, S, Q, on, lf); S.RI = k.RI; S.kb.set(fb); } if (fresh || !(S.fr & 1)) seascape(k, S, Q); if (fresh || S.fr & 1) nearsea(k, S, Q); else { fb.set(S.kc); searamps(k, S, Q, 7); crests(k, S, 5); }
    ashore(k, S, Q, lf);
    v = S.lamp * (1 - k.dw * 0.75); if (v > 0.03) k.G.push([115, 34, 13, '#ffb050', 0.42 * v]);
    surf(k, S, Q); lap(k, S, Q); drive(k, S, Q);
    if (S.fg > 0.02) k.G.push([115, 34, 12, '#ffc060', 0.5 * S.fg * (1 - 0.4 * k.dw)]);
    for (i = 0; i < k.G.length; i++) { v = k.G[i]; if (v[4] > 0.02) halo(v[0], v[1], v[2], v[3], v[4]); }
    fall(k, S, fresh);
  } });
