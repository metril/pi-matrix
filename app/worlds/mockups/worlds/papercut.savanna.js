/* Savanna: a waterhole on a high African plain under a tall snow-topped mountain. Fixed place: rock ledge with a dry hollow at the left, the mountain, two far acacias, the pool, a warthog burrow in an earth bank, one big acacia at the right.
   Cast: elephant and calf, giraffe with an oxpecker, stallion zebra (broad stripes) and a slim young mare (fine stripes), lion, warthog, ostrich, crowned crane, hippo.
   Every hour of every weather has a plan: who stands where doing what. A new plan makes each one finish, get up, walk to the new place and settle; those not needed leave past the edge. Joints (head, trunk, legs, wings) are eased numbers, so any change can turn back at any moment. */
var E7 = 1e-7;
/* s sky, g light, a/r lit and shaded mountain, n its snow, b far plain, m golden grass, q near ground, k dark paper, w water, t tree crown, x rock, c1 c2 clouds, o1 o2 of overcast */
var SC = {
  clear: [{ s: '#8cd4f0', g: '#fffbdc', a: '#a4b4ec', r: '#8494d8', n: '#ffffff', b: '#fce48c', m: '#fcc850', q: '#fcac5c', k: '#6c3c70', w: '#58b8dc', t: '#58b070', x: '#c88ca8' }, { s: '#f08044', g: '#fff4a4', a: '#c46080', r: '#94487c', n: '#ffc89c', b: '#f8984c', m: '#e87440', q: '#b84c50', k: '#341440', w: '#e07850', t: '#6c2c54', x: '#7c3860' }, { s: '#1c3c90', g: '#94bcf8', a: '#5474c4', r: '#34509c', n: '#dce8ff', b: '#4c70b8', m: '#5c80c0', q: '#4464a4', k: '#0c1438', w: '#3058a8', t: '#1c3464', x: '#34487c' }],
  partly: [{ s: '#5cb0ec', g: '#f4fcff', a: '#90b4e4', r: '#6c94d0', n: '#ffffff', b: '#e8e488', m: '#d8d85c', q: '#f0c06c', k: '#4c4474', w: '#4c9cdc', t: '#4c9c68', x: '#b090b8', c1: '#ffffff', c2: '#c4dcf4' }, { s: '#7898cc', g: '#ffdca0', a: '#8c80b8', r: '#6c68a4', n: '#ffdcb8', b: '#dca48c', m: '#c48484', q: '#8c6484', k: '#28204c', w: '#7c8cbc', t: '#4c4870', x: '#685480', c1: '#8874ac', c2: '#ffcc90' }, { s: '#28689c', g: '#b0e0f0', a: '#5490b4', r: '#386c98', n: '#dcf4fc', b: '#4c8ca8', m: '#609cac', q: '#447890', k: '#0a2034', w: '#3478a0', t: '#1c4860', x: '#345c78', c1: '#4c80a8', c2: '#c0e4f4' }],
  windy: [{ s: '#fcdc94', g: '#fffce0', a: '#e4b8c4', r: '#cc9cb8', n: '#fffaf0', b: '#fcd078', m: '#ffd860', q: '#fcb878', k: '#84486c', w: '#7cc4c4', t: '#78b45c', x: '#d89c98', c1: '#fff4d8', c2: '#f8c890' }, { s: '#d84c5c', g: '#ffc87c', a: '#a43c68', r: '#7c305c', n: '#ff9c80', b: '#e06858', m: '#cc5058', q: '#8c3858', k: '#2c0c30', w: '#b84860', t: '#541c44', x: '#642850', c1: '#8c2c54', c2: '#ffa468' }, { s: '#705090', g: '#f0c8d8', a: '#806cac', r: '#5c4c88', n: '#f0dcec', b: '#806ca8', m: '#987cac', q: '#6c5488', k: '#1c1030', w: '#5c5498', t: '#3c2c5c', x: '#504070', c1: '#8468a0', c2: '#e4bcd4' }],
  cloudy: [{ s: '#e8ecf0', g: '#ffffff', a: '#a4b0cc', r: '#8c9cc0', n: '#f4f8fc', b: '#dcd4ac', m: '#dcc88c', q: '#d0ac90', k: '#584c70', w: '#94b4c8', t: '#7ca484', x: '#a894ac', o1: '#bcc8d8', o2: '#acb8cc', of: '#e4e8f0' }, { s: '#f0d890', g: '#fffcc8', a: '#8c84a4', r: '#6c6890', n: '#f8dca8', b: '#d8b47c', m: '#b89078', q: '#7c6478', k: '#28203c', w: '#bca488', t: '#484864', x: '#5c5070', o1: '#6c6488', o2: '#585478', of: '#dcb48c' }, { s: '#5c7488', g: '#c4dce0', a: '#54687c', r: '#405468', n: '#b0c4d0', b: '#5c7888', m: '#6c8890', q: '#4c6474', k: '#101c28', w: '#547488', t: '#28404c', x: '#3c5060', o1: '#344858', o2: '#2a3c4c', of: '#6c8898' }],
  fog: [{ s: '#f4f0ec', g: '#ffffff', a: '#dcdce8', r: '#ccd0e0', n: '#fcfcff', b: '#ece4d8', m: '#e4d4b8', q: '#d8bca4', k: '#786484', w: '#c0d4dc', t: '#a0b8a4', x: '#c4acb8' }, { s: '#f4b080', g: '#fff0b8', a: '#e09c8c', r: '#cc8484', n: '#ffdcb0', b: '#f0b080', m: '#e09c78', q: '#b47474', k: '#58305c', w: '#e8a880', t: '#946074', x: '#905c74' }, { s: '#587094', g: '#e4ecec', a: '#6c84a4', r: '#5c7494', n: '#a4b8cc', b: '#7088a8', m: '#7890ac', q: '#58708c', k: '#1c2840', w: '#6884a4', t: '#3c5070', x: '#4c6080' }],
  rain: [{ s: '#c0dce0', g: '#f0fcf8', a: '#94b0c4', r: '#7c9cb4', n: '#e4f0f4', b: '#b8d0a4', m: '#a4cc80', q: '#c0a888', k: '#3c4c70', w: '#6cacbc', t: '#549c78', x: '#8c88a8', o1: '#8ca8b8', o2: '#7c98ac', of: '#b4ccd4' }, { s: '#78acb0', g: '#f8ecb4', a: '#5c8094', r: '#486c84', n: '#c4d4c0', b: '#88a88c', m: '#6c9480', q: '#5c6878', k: '#141c38', w: '#6ca0a0', t: '#2c5458', x: '#445470', o1: '#3c5c70', o2: '#304c60', of: '#7c9c9c' }, { s: '#3478a0', g: '#a8dcec', a: '#3c6888', r: '#2c5474', n: '#8cb4c8', b: '#407890', m: '#4c8c98', q: '#386478', k: '#08182c', w: '#4488a8', t: '#1c4454', x: '#284c64', o1: '#1c3c54', o2: '#183248', of: '#4c80a0' }],
  downpour: [{ s: '#a8b4e4', g: '#e8ecff', a: '#8890c4', r: '#7480b4', n: '#d4d8f4', b: '#8cb0a8', m: '#74b094', q: '#cc9494', k: '#38305c', w: '#c8a0a8', t: '#408878', x: '#8078a4', o1: '#707cb0', o2: '#606ca4', of: '#98a4d0' }, { s: '#7070b8', g: '#ffb8b8', a: '#5c5494', r: '#4c4884', n: '#b0a0c8', b: '#6c7894', m: '#547480', q: '#885c78', k: '#140c30', w: '#a0688c', t: '#244858', x: '#483c68', o1: '#343468', o2: '#2a2858', of: '#7064a4' }, { s: '#4048a0', g: '#b0b4f8', a: '#444c94', r: '#343c80', n: '#8488c8', b: '#485894', m: '#486494', q: '#50508c', k: '#0a0828', w: '#5c64a8', t: '#1c3058', x: '#30305c', o1: '#24244c', o2: '#1c1c40', of: '#5058a0' }],
  hail: [{ s: '#d8ecff', g: '#ffffff', a: '#9cb4e4', r: '#809cd4', n: '#ffffff', b: '#c4dcb8', m: '#b4d49c', q: '#d0b8b0', k: '#3c3c74', w: '#74a4dc', t: '#549c90', x: '#988cb8', o1: '#7088bc', o2: '#6078b0', of: '#dcecff' }, { s: '#e4e08c', g: '#ffffcc', a: '#6c80a0', r: '#54688c', n: '#e8e8b0', b: '#a8b484', m: '#7c9c80', q: '#686c80', k: '#141c38', w: '#98a888', t: '#2c5458', x: '#485470', o1: '#3c5080', o2: '#304070', of: '#c4c48c' }, { s: '#6484c8', g: '#dce8ff', a: '#6080bc', r: '#4864a0', n: '#dce4ff', b: '#6484b0', m: '#7094b0', q: '#506c98', k: '#0c1434', w: '#5474b4', t: '#24446c', x: '#3c5080', o1: '#28386c', o2: '#202c5c', of: '#8098d0' }],
  sleet: [{ s: '#d0c8d0', g: '#f4f0f0', a: '#aca8bc', r: '#9894ac', n: '#f0ecf0', b: '#ccc4bc', m: '#c8bcb0', q: '#b4b0bc', k: '#4c4460', w: '#94a4b8', t: '#8c9c98', x: '#9c90a8', o1: '#a09cac', o2: '#908c9c', of: '#c8c4cc' }, { s: '#a898b4', g: '#fcd8b0', a: '#7c7090', r: '#686080', n: '#d8bcb8', b: '#a48c94', m: '#8c7c8c', q: '#706c84', k: '#1c1830', w: '#8c84a0', t: '#4c4c64', x: '#544c68', o1: '#544c68', o2: '#484058', of: '#9c88a0' }, { s: '#707088', g: '#d4d0d8', a: '#605c78', r: '#504c68', n: '#b4b0c4', b: '#6c6c84', m: '#7c7c90', q: '#5c5c78', k: '#14121e', w: '#64708c', t: '#38384c', x: '#444058', o1: '#343248', o2: '#2a283c', of: '#74748c' }],
  snow: [{ s: '#c0dcfc', g: '#ffffff', a: '#b0c8f0', r: '#94b0e4', n: '#ffffff', b: '#ecf4ff', m: '#f8fcff', q: '#eaf0ff', k: '#4c4c84', w: '#74a8dc', t: '#6ca89c', x: '#a098c4', c1: '#f4f8ff', c2: '#d4e4fc' }, { s: '#a08cd4', g: '#ffd4c0', a: '#9880cc', r: '#7c6cb8', n: '#ffc8c0', b: '#c8b0e0', m: '#c0b0e8', q: '#a49cdc', k: '#241c4c', w: '#8c7ccc', t: '#544c84', x: '#64548c', c1: '#8c78bc', c2: '#ffc4b8' }, { s: '#3c60b8', g: '#b8d0ff', a: '#6484d0', r: '#4c6cbc', n: '#e8f0ff', b: '#84a0e0', m: '#94b0ec', q: '#7c98dc', k: '#0c1440', w: '#3c60b4', t: '#24407c', x: '#3c508c', c1: '#5c7cc4', c2: '#b4ccfc' }],
  lightning: [{ s: '#fce4d0', g: '#fff8e0', a: '#b4a0dc', r: '#988ccc', n: '#fff4f8', b: '#fcd090', m: '#f8c060', q: '#f4a078', k: '#5c3474', w: '#c4a0d0', t: '#74a080', x: '#b484b0' }, { s: '#6cb4a8', g: '#fcf0a8', a: '#50809c', r: '#406c8c', n: '#c8e0b8', b: '#90b48c', m: '#789884', q: '#546c80', k: '#141838', w: '#78a89c', t: '#2c4c5c', x: '#3c5470' }, { s: '#6c4cb4', g: '#ecc8ff', a: '#7058b4', r: '#54409c', n: '#d8c4f8', b: '#7858b0', m: '#8868b4', q: '#604894', k: '#140830', w: '#6448a8', t: '#382460', x: '#483074' }],
  storm: [{ s: '#ffe89c', g: '#fffcd4', a: '#94a0b8', r: '#8090ac', n: '#e4e4d8', b: '#d0c88c', m: '#a8b090', q: '#9c98a4', k: '#34345c', w: '#8c9cac', t: '#54887c', x: '#787898', o1: '#687894', o2: '#586888', of: '#c8c4b0' }, { s: '#f8b848', g: '#fff4a8', a: '#5c6490', r: '#4c5480', n: '#e0c0a0', b: '#c89c78', m: '#7c7c9c', q: '#5c6088', k: '#101430', w: '#8c84a0', t: '#2c4060', x: '#404874', o1: '#3c446c', o2: '#303860', of: '#8c7888' }, { s: '#58b4a4', g: '#c4fce0', a: '#3c7078', r: '#305c68', n: '#94c4bc', b: '#488880', m: '#447c7c', q: '#346068', k: '#04141a', w: '#4c8c8c', t: '#183c44', x: '#24464e', o1: '#1c3c44', o2: '#142e38', of: '#4c8884' }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning: day, dusk, night */
var GS = [[0.75, 0.95, 0.75], [0.4, 0.95, 0.7], [0.5, 0.9, 0.8], [0.55, 0.9, 0.7], [0.85, 0.95, 0.9], [0.6, 0.95, 0.7], [0.55, 0.95, 0.75], [0.5, 0.9, 0.45], [0.45, 0.85, 0.8], [0.8, 0.95, 0.75], [0.45, 0.85, 0.7], [0.8, 0.95, 0.9]],
  LGE = [[0.85, 0.5], [0.4, 0.25], [0.3, 0.3], [0.6, 0.45], [0.4, 0.35], [0.7, 0.4], [0.6, 0.45], [0.3, 0.2], [0.3, 0.25], [0.6, 0.4], [0.3, 0.2], [0.8, 0.6]],
  LEV = [[0.4, 0.4, 0.4], [0.4, 0.4, 0.4], [0.7, 0.7, 0.7], [0.4, 0.4, 0.4], [0.8, 0.8, 0.8], [0.15, 0.15, 0.15], [0.4, 0.4, 0.4], [0.45, 0.45, 0.45], [1, 1, 1], [0.55, 0.55, 0.55], [0.55, 0.55, 0.55], [0.1, 0.1, 0.1]],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];
/* [x or [from, to], pose, facing, y (0: own lane), sink in the water]; the lion: [place, pose, facing], place 'top', 'den' or x on the plain */
var PL = [
  { E: [71, 'spray', -1, 57, 4], K: [38, 'bath', 1, 56, 2], G: [86, 'browse', 1], L: ['top', 'sleep', 1] },
  { G: [74, 'drink', -1, 53], W: [92, 'kneel', -1], Z: [34, 'graze', 1], H: [44, 'float', 1], L: ['top', 'lie', 1] },
  { E: [50, 'cover', 1], K: [67, 'tuck', 1], Z: [88, 'rest', 1], H: [34, 'yawn', 1], L: ['den', 'lie', 1] },
  { K: [68, 'toss', -1], E: [40, 'watch', 1], Z: [88, 'shake', -1], L: ['top', 'sit', 1] },
  { E: [48, 'brace', 1], K: [65, 'tuck', 1], Z: [87, 'brace', 1], L: ['den', 'lie', 1] },
  { K: [[30, 58], 'chase', 1], E: [84, 'flap', -1], L: ['top', 'stand', 1] },
  { O: [[30, 64], 'race', 1], Z: [89, 'graze', -1], H: [62, 'float', 1], L: ['top', 'lie', 1] },
  { G: [58, 'look', 1], E: [88, 'loom', -1], C: [34, 'strut', 1], H: [70, 'float', -1] },
  { K: [63, 'stomp', 1, 55, 1], E: [37, 'raise', 1], W: [88, 'wallow', -1], L: ['den', 'sit', 1] },
  { O: [34, 'hop', 1], E: [76, 'brace', -1], K: [59, 'tuck', -1], W: [92, 'hole', -1], L: ['den', 'lie', 1] },
  { Z: [52, 'slip', 1], E: [86, 'touch', -1], L: ['den', 'sit', 1] },
  { E: [36, 'watch', 1], K: [57, 'watch', 1], Y: [80, 'look', 1], L: ['top', 'stand', 1] },
  /* dusk */
  { E: [[30, 58], 'stroll', 1], K: [[50, 88], 'follow', 1], G: [93, 'look', -1], L: ['top', 'sit', 1] },
  { G: [56, 'sit', 1], W: [86, 'kneel', -1], C: [34, 'stand', 1], L: ['top', 'lie', 1] },
  { H: [58, 'grass', 1, 52, 0], Z: [87, 'rest', -1], Y: [34, 'rest', 1], L: ['den', 'sleep', 1] },
  { G: [86, 'browse', 1], K: [58, 'flakes', 1], E: [34, 'watch', 1], L: ['top', 'lie', 1] },
  { G: [40, 'sit', 1], Z: [66, 'brace', 1], Y: [87, 'brace', 1], L: ['den', 'lie', 1] },
  { O: [60, 'dance', 1], Y: [88, 'look', -1], W: [38, 'kneel', -1], L: ['top', 'stand', 1] },
  { Z: [58, 'roll', 1], Y: [87, 'look', -1], O: [34, 'peck', 1], L: ['top', 'lie', 1] },
  { C: [40, 'dance', 1], E: [86, 'loom', -1], K: [66, 'loom', -1], H: [64, 'float', -1] },
  { E: [[58, 69], 'wade', 1, 58, 5], K: [35, 'tuck', 1], W: [92, 'hole', -1], L: ['den', 'lie', 1] },
  { K: [60, 'sweep', -1], E: [86, 'cover', -1], O: [32, 'duck', 1], L: ['den', 'lie', 1] },
  { Z: [55, 'rest', 1], Y: [79, 'rest', -1], G: [31, 'shake', 1], L: ['den', 'sleep', 1] },
  { G: [32, 'look', 1], E: [57, 'watch', 1], W: [86, 'look', -1], L: ['top', 'roar', 1] },
  /* night */
  { E: [36, 'sleep', 1], K: [61, 'sleep', 1], H: [92, 'grass', -1, 52, 0], L: ['top', 'roar', 1] },
  { L: [50, 'drink', 1], G: [82, 'doze', -1], W: [92, 'hole', -1] },
  { Z: [42, 'rest', 1], Y: [66, 'rest', -1], H: [88, 'grass', -1, 52, 0], L: ['den', 'sleep', 1] },
  { E: [54, 'cover', 1], K: [71, 'tuck', 1], Y: [90, 'rest', 1], C: [32, 'oneleg', 1], L: ['den', 'sleep', 1] },
  { E: [58, 'brace', 1], K: [75, 'tuck', 1], Y: [32, 'brace', 1], W: [92, 'hole', -1], L: ['den', 'lie', 1] },
  { Z: [38, 'look', -1], Y: [62, 'look', 1], C: [84, 'oneleg', -1], L: ['top', 'stand', 1] },
  { L: [[34, 64], 'prowl', 1], G: [86, 'browse', 1], H: [70, 'float', -1] },
  { H: [58, 'grass', 1, 52, 0], C: [34, 'oneleg', 1], E: [88, 'loom', -1] },
  { H: [58, 'yawn', 1], E: [84, 'raise', -1], K: [40, 'stomp', 1, 55, 1], L: ['den', 'sleep', 1] },
  { O: [50, 'duck', 1], Z: [79, 'brace', -1], W: [92, 'hole', -1], L: ['den', 'lie', 1] },
  { E: [62, 'cover', -1], K: [45, 'tuck', -1], Y: [90, 'rest', -1], L: ['den', 'sleep', 1] },
  { Z: [34, 'look', 1], Y: [56, 'look', 1], W: [77, 'look', 1], L: ['top', 'stand', 1] }];
/* ---- sprites, all looking right ---- */
var EB = ['....bbbbb......bbbb..', '..bbbbbbbbbbbbbbbbbb.', '.bbbbbbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbbbbbbb', '.bbbbbbbbbbbbbbbbbbbb', '.bbbbbbbbbbbbbbbbbbb.', '.bbbbbddddddddbbbbbb.', '..bbbb........bbbbb..'],
  EH = ['..hhhh...', '.hhhhhhh.', 'hhhhhhhhh', 'hhhhhhkhh', 'hhhhhhhhh', 'hhhhhhhhh', '.hhhhhhhh', '..hhhhhhh', '...hhh...', '....h....'], EE = ['..eeeee.', '.eeeeeee', 'eeeeeeee', 'eeeeeeee', 'eeeeeeee', 'eeeeeee.', '.eeeeee.', '.eeeee..', '..eeee..', '...ee...'],
  KB = ['...bbbbbb...', '.bbbbbbbbbb.', 'bbbbbbbbbbbb', 'bbbbbbbbbbbb', 'bbbbbbbbbbbb', 'bbbbbbbbbbbb', '.bbbddddbbb.'], KH = ['.t.t...', '.hhhh..', 'hhhhhh.', 'hhhhkhh', 'hhhhhhh', '.hhhhhh', '..hhhh.'], KE = ['.eee.', 'eeeee', 'eeeee', 'eeeee', '.eee.', '..e..'],
  GB = ['.........gg...', '.......gggsg..', '....ggsggsgggg', '.ggsggsggsggsg', 'ggsgggsggsggsg', 'gsggsssgsggssg', 'gsgggsggsgssgg', '.gsssgggsgggg.', '..ggg.....ggg.'], GH = [['.k.k...', '.g.g...', 'ggggg..', '.ggkggg', '.gggggs', '...ggss'], ['.k.....', 'kgg....', 'ggkg...', '.gggg..', '..gggg.', '...ggss', '....ss.'], ['...k.gg', '..gg.ss', '.ggkgg.', 'gggggg.', '.ggg...', '..g....']],
  ZB = ['.wkwwkwwkww..', 'wwkwwkwwkwwkw', 'wwkwwkwwkwwkw', 'wkwwwkwwkwwkw', 'kwwwwwwwwwkww', '.wwk.....kww.'], ZN = [['.....m.m..', '....mwwww.', '...mwwwewk', '...mkwwwkk', '..mwwwk...', '..mkkkk...', '.mwwwww...', '.mkkkk....'], ['..........', '..........', '....mm.m..', '..mmwkwww.', '.mkwkwwewk', '.mkwkwwwkk', '.wkwkw....', '.wkww.....'], ['..........', '..........', '..mmm.....', '.mkwkmm...', '.wkwkwkm..', '.wkwkwkwm.', '.wkww.kwew', '......wwww', '.......wkk', '.......kk.']],
  YB = ['.wkwwkwkw..', 'wkwkwwkwkwk', 'wkwkwwkwkwk', 'kwkwwkwwkww', '.wwwwwwwkw.', '..wk...kw..'], YN = [['...mm.m.', '...mwww.', '..mwwewk', '..mkwwkk', '.mwwk...', 'mmkkk...', 'mwwww...', '.kkk....'], ['........', '........', '..mmm.m.', '.mkwwww.', 'mwkwwewk', 'mwkwwwkk', '.wkw....', '.kww....'], ['........', '........', '.mmm....', 'mkwkmm..', 'mkwkwkm.', '.kwkwkm.', '.kww.wew', '.....www', '.....wkk', '......k.']],
  LB = ['.aaaaaaaaaa.', 'aaaaaaaaaaaa', 'aaaaaaaaaaaa', 'aaaaaaaaaaaa', '.aabbbbbaaa.', '.aa......aa.'], LH = [['...mmmm.', '..mmammm', '.mmmaaa.', 'mmmmaeaa', 'mmmmaaak', 'mmmmmwww', '.mmmmmw.', '..mmmm..'], ['...mmmm.', '..mmammk', '.mmmaaak', 'mmmmeaaa', 'mmmmaarr', 'mmmmmrr.', '.mmmmwww', '..mmmm..'], ['...mmmm.', '..mmammm', '.mmmaaa.', 'mmmmaaaa', 'mmmmaeek', 'mmmmmwww', '.mmmmmw.', '..mmmm..']],
  WB = ['.mm.mmmm...', 'mbbmbbbbmm.', 'bbbbbbbbbbb', 'bbbbbbbbbbb', '.bbbbbbbbb.', '.bb....bbb.'], WH = [['.mb....', 'mbbb...', 'bbebbb.', '.bbbbbb', '..bbtbk', '...tt..'], ['.mb....', 'mbbb...', 'bbbb...', '.bebb..', '.bbbbb.', '..btbbk', '...t.kk']],
  OB = ['..bbbbbb.', '.bbbbbbbb', 'bbbbbbbbb', 'wwbbbbbbb', '.wwbbbbb.', '...bbb...'], OH = [['.pp..', 'ppep.', '.pppp', '.p...'], ['.....', '.pp..', 'ppep.', '.pppp']],
  CB = ['.aaaaa.', 'wwaaaaa', 'wwwwaaa', 'rwwwaa.', 'rr.....'], CH_ = ['g.g.g.', '.ggg..', '.kkk..', 'kwekkk', '.wk...', '.r....'],
  HB = ['...bbbbbbbbbb...', '.bbbbbbbbbbbbbb.', 'bbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbb', 'bbbbbbbbbbbbbbbb', '.bbbbbbbbbbbbbb.', '.bbbpppppppbbbb.'], HH = ['.p........', '.bbb......', 'bbebbb....', 'bbbbbbbbb.', 'bbbbbbbkbb', 'bbbbbbbbbb', '.ppppppppp', '..ppppppp.'];
/* ---- papers ---- */
var MATS = { sky: 0, mo2: 0.2, moon: 0.4, tc1: 0.64, tc2: 0.63, tc3: 0.62, tc4: 0.61, tc5: 0.6, cl3: 0.5, cl1: 0.55, cl2: 0.56, p1: 1, p1s: 1, p1c: 1.01, p1d: 1.01, ov3: 1.2, of: 1.205, ov: 1.25, of2: 1.255, ov2: 1.3, of3: 1.305, mi1: 1.4, pb: 1.6, pb2: 1.61, ac: 2, acl: 2.05, mi2: 2.5, pl: 3, pl2: 3.005, mi3: 3.5, rk: 4, rkt: 4.02, rks: 4.01, hol: 4.005, gr: 4.2, ge: 4.21, gp: 4.205, mud: 4.22, wat: 4.3, wa2: 4.305, ice: 4.32, wl: 4.33, sla: 4.48, slt: 4.49, bk: 5.2, bkt: 5.21, bkh: 4.4, tr: 5.5, trs: 5.505, lf: 5.6, lf2: 5.605, fg: 5.8, fg2: 5.805 };
/* animals: every one its own papers and its own row */
var OWN = {
  Ga: '#e4743c', Gs: '#ffe0a8', Gd: '#b45440', Gk: '#5c2c40', Xb: '#8c5c6c', Xr: '#ff4c3c',
  Ob: '#4c4068', Ow: '#ffffff', Op: '#f4a4a0', Od: '#cc7c84', Ok: '#30203c',
  Zw: '#ffffff', Zk: '#403458', Zd: '#a49cb8', Ze: '#241c38',
  Eb: '#9c70a0', Ed: '#7c5488', Ee: '#c08cac', Et: '#fffbe8', Ek: '#2c1838',
  Yw: '#fff0dc', Yk: '#80506c', Yd: '#b89cac', Ye: '#301c38',
  La: '#f8b850', Lm: '#b84c34', Lb: '#ffe0a0', Lk: '#482038', Lr: '#e85c5c', Ld: '#cc8c44',
  Kb: '#b48cb4', Kd: '#9470a0', Ke: '#dcacc4', Kt: '#6c4878', Kk: '#2c1838',
  Wb: '#b0788c', Wm: '#5c3050', Wt: '#fff8e4', Wk: '#381c34', Wd: '#84546c', We: '#ffffff',
  Ca: '#8ca0c4', Cw: '#ffffff', Cg: '#ffd03c', Cr: '#e8484c', Ck: '#342c50',
  Hb: '#a87c9c', Hp: '#eca4ac', Hk: '#381c3c', Hm: '#f07c8c', Ht: '#fffcec', Hd: '#845c80' };
var DEP = { G: 4.5, X: 4.52, O: 4.55, Z: 4.6, E: 4.65, Y: 4.7, L: 4.46, K: 4.8, W: 4.85, C: 4.9, H: 4.95 };
var mats = {}, pal = {}, gl = {};
(function () {
  var nm, h;
  for (nm in MATS) mats[nm] = [MATS[nm], '#ffffff', '#ffffff', '#ffffff', { g: nm === 'sky' ? 1 : 0 }];
  for (nm in OWN) mats[nm] = [DEP[nm.charAt(0)] + (/^(Ee|Ke|Et|Lm)$/.test(nm) ? 0.01 : 0), '#ffffff', '#ffffff', '#ffffff', { g: 0, nc: 1, nr: /^(Eb|Kb|Hb|Ga|La)$/.test(nm) ? 0 : 1 }];
  ['mo2', 'moon', 'cl1', 'cl2', 'ov', 'ov2', 'ov3', 'of', 'of2', 'of3', 'tc1', 'tc2', 'tc3', 'tc4', 'tc5', 'mi1', 'mi2', 'mi3', 'hol', 'wat', 'wa2', 'wl', 'ice', 'mud', 'gp', 'ge', 'rks', 'p1c', 'p1d', 'bkh', 'pb2', 'pl2', 'trs', 'gr'].forEach(function (n) { mats[n][4].nc = 1; });
  ['mo2', 'ov', 'ov2', 'ov3', 'of', 'of2', 'of3', 'tc1', 'tc2', 'tc3', 'tc4', 'tc5', 'mi1', 'mi2', 'mi3', 'hol', 'wat', 'wa2', 'wl', 'ice', 'mud', 'gp', 'ge', 'rks', 'p1c', 'p1d', 'p1s', 'bkh', 'pb2', 'pl2', 'trs', 'lf2', 'fg', 'fg2'].forEach(function (n) { mats[n][4].nr = 1; });
  ['of', 'of2', 'of3', 'wa2', 'wl', 'ice', 'gp', 'ge', 'p1c', 'p1d', 'mo2', 'pb2', 'pl2', 'hol', 'rks', 'bkh', 'fg2'].forEach(function (n) { mats[n][4].ns = 1; });
  ['p1', 'p1s'].forEach(function (n) { mats[n][4].g = 0.24; }); ['pb', 'pb2'].forEach(function (n) { mats[n][4].g = 0.4; }); ['pl', 'pl2'].forEach(function (n) { mats[n][4].g = 0.14; }); ['ov', 'ov2', 'ov3'].forEach(function (n) { mats[n][4].g = 0.12; });
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {};
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      var e = SC[wx][h], sn = n === 3, o1 = e.o1 || mix(e.s, e.a, 0.6), o2 = e.o2 || mix(e.s, e.r, 0.8), of = e.of || mix(e.s, e.g, 0.5), o3 = mix(o1, of, 0.5), wh = ['#ffffff', '#ffe8dc', '#c8d8ff'][h];
      put('sky', h, e.s); put('mo2', h, mix(e.s, e.g, h === 1 ? 0.5 : 0.36)); put('moon', h, n === 7 && h === 0 ? mix(e.s, '#fffce8', 0.8) : h === 1 ? mix(e.g, '#fff0a0', 0.3) : h === 2 ? mix(e.g, '#fffae8', 0.7) : '#fffff4');
      put('cl1', h, e.c1 ? e.c1 : mix(e.s, e.g, 0.5)); put('cl2', h, e.c2 || mix(e.s, e.g, 0.8)); put('cl3', h, mix(e.c1 || mix(e.s, e.g, 0.5), e.s, 0.42)); if (n === 6 && h === 2) { put('cl1', h, mix(e.s, '#ecf8ff', 0.66)); put('cl2', h, mix(e.s, '#ecf8ff', 0.4)); put('cl3', h, mix(e.s, '#ecf8ff', 0.5)); } put('ov', h, o1); put('ov2', h, o2); put('ov3', h, o3); put('of', h, mix(o3, of, 0.5)); put('of2', h, mix(o1, of, 0.28)); put('of3', h, mix(o2, of, 0.2));
      [['#fff8ec', '#dccdf0', '#ae9ad8', '#8472bc', '#5e4e98'], ['#e4d8a4', '#b0a498', '#7c7090', '#54487c', '#3c3064'], ['#e4c8fc', '#b48ce0', '#8460bc', '#5c3c98', '#402878']][h].forEach(function (c, i) { put('tc' + (i + 1), h, c); });
      put('p1', h, e.a); put('p1s', h, e.r); put('p1c', h, e.n); put('p1d', h, mix(e.n, e.r, h ? 0.42 : 0.3));
      ['mi1', 'mi2', 'mi3'].forEach(function (q, i) { put(q, h, n === 7 ? mix(['#ffffff', '#ffe4b4', '#b4c8dc'][h], e.b, i * 0.16) : mix(mix(e.s, e.g, 0.5), e.b, 0.2 + i * 0.15)); });
      put('pb', h, e.b); put('pb2', h, mix(e.b, e.m, 0.5)); put('pl', h, e.m); put('pl2', h, mix(e.m, sn ? e.r : e.q, sn ? 0.22 : 0.5)); put('ac', h, mix(e.t, e.b, 0.45)); put('acl', h, mix(e.t, e.b, 0.35));
      put('gr', h, e.q); put('ge', h, mix(e.q, e.g, h ? 0.24 : 0.36)); put('gp', h, mix(e.q, sn ? e.r : e.k, sn ? 0.24 : 0.14)); put('mud', h, mix(e.q, sn ? e.w : e.k, sn ? 0.3 : [0.26, 0.3, 0.3][h]));
      put('wat', h, e.w); put('wa2', h, mix(e.w, e.g, 0.4)); put('wl', h, mix(e.w, '#ffffff', [0.7, 0.5, 0.45][h])); put('ice', h, mix(e.w, wh, [0.8, 0.62, 0.55][h]));
      put('rk', h, e.x); put('rkt', h, mix(e.x, e.g, 0.42)); put('rks', h, mix(e.x, e.k, 0.24)); put('hol', h, mix(e.x, e.k, [0.55, 0.6, 0.55][h])); put('sla', h, mix(e.x, e.k, 0.12)); put('slt', h, sn ? wh : mix(e.x, e.g, 0.42));
      put('bk', h, mix(e.q, e.k, 0.2)); put('bkt', h, sn ? wh : mix(e.q, e.g, 0.2)); put('bkh', h, mix(e.q, e.k, 0.75));
      put('tr', h, mix(e.x, e.k, 0.42)); put('trs', h, mix(e.x, e.k, 0.2)); put('lf', h, e.t); put('lf2', h, mix(e.t, e.k, 0.24)); put('fg', h, sn ? mix(e.q, e.r, 0.3) : mix(e.m, e.k, [0.16, 0.42, 0.42][h])); put('fg2', h, sn ? wh : mix(e.m, e.q, 0.4));
      for (nm in OWN) { var z = /^[ZCO]w$|^We$|^Et$/.test(nm), q = mix(OWN[nm], e.k, [n === 2 || n === 4 || n === 8 || n === 10 ? 0.07 : 0, z ? 0.2 : 0.26, z ? 0.24 : 0.32][h]); put(nm, h, h ? mix(q, e.s, h === 1 ? 0.1 : 0.16) : q); }
    }
    var ov = n === 0 || n === 3 || n === 5 || n === 6; gl[wx] = { x: [n === 11 ? 40.01 : n === 4 ? 86.01 : 82.01, 86.01, ov || n === 7 ? 80.01 : n === 4 ? 86.01 : 70.01], y: [ov ? 12.01 : n === 4 ? 38.01 : n === 11 ? 30.01 : 34.01, 35.01, ov || n === 7 ? 12.01 : 37.01], r: n === 4 ? 60.01 : ov ? 82.01 : 74.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- helpers ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function PCOL(nm, S, w3) { var i, h, r = [0, 0, 0], c, s = 0, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = C(pal[WXN[i]][nm][h]); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
/* the pool: its edge rises and falls with the rain */
function shore(x, lv) { var u = (x - 56) / (31 + 13 * lv); u = u * u; return u >= 1 ? 99 : 55.6 - 2.8 * lv + 7 * u * u + 0.5 * m_sin(x * 0.31) + 0.35 * m_sin(x * 0.73); }

/* ---- drawing in an animal's own frame: x forward from its middle, y up from its feet (negative) ---- */
var aX = 0, aR = 0, aY = 0, aF = 1, aC = 99, DR = PI / 180, TIP = [0, 0, 0];
function dot(X, Y, m) { if (Y < aC) zs(X, Y, m); }
function bl(rows, pm, lx, ly, sx, sh) { var j, i, r, n = rows[0].length, c, m, X, Y = m_round(aY + ly), f = aF * (sx || 1), X0 = m_round(aX) + lx * aF, dy = 0; for (i = 0; i < n; i++) { X = m_floor(X0 + (i + 0.5) * f); if (sh) dy = m_round(sh * i / (n - 1)); for (j = 0; j < rows.length; j++) { c = rows[j].charAt(i); if (c === '.') continue; m = pm[c]; if (m === undefined) continue; dot(X, Y + j + dy, m); if (f > 1 || f < -1) dot(X + (f > 0 ? 1 : -1), Y + j + dy, m); } } }
function sq(lx, ly, w, h, m) { var X = m_round(m_round(aX) + lx * aF - w / 2), Y = m_round(aY + ly - h / 2), i, j; for (j = 0; j < h; j++) for (i = 0; i < w; i++) dot(X + i, Y + j, m); }
/* a chain of short links: trunk, neck, tail; TIP is where it ends */
function chain(lx, ly, t0, t1, n, len, w0, w1, m, m2) { var i, a = t0, x = lx, y = ly, w, q; for (i = 0; i <= n * 2; i++) { w = m_round(w0 + (w1 - w0) * i / (n * 2)); q = m2 && i % 3 === 2 ? m2 : m; sq(x, y, w, w, q); if (i < n * 2) { a = t0 + t1 * i / 2; x += m_cos(a * DR) * len / 2; y += m_sin(a * DR) * len / 2; } } TIP[0] = x; TIP[1] = y; TIP[2] = a; }
/* a leg: thigh and shank with a joint that bends as the foot swings forward; the standing foot stays where it is on the ground */
function leg(hx, hy, ph, a, st, w, bend, m, hf, sp, dn) {
  var P = st / 0.3, u = ((a.ds / P + ph) % 1 + 1) % 1, fx, lift = 0, y, t, x, kx, ky, fy, X, i; if (u < 0.6) fx = st - 2 * st * u / 0.6; else { t = (u - 0.6) / 0.4; fx = -st + 2 * st * t; lift = m_sin(t * PI); }
  fx = hx + (fx + aR * aF) * a.g + (sp || 0); fy = -lift * a.g * (hy < -9 ? 2.4 : 1.7); hy = m_min(-1, hy + (dn || 0)); kx = (hx + fx) / 2 + bend * (0.35 + lift * a.g * 1.7); ky = (hy + fy) / 2;
  for (y = m_round(hy); y < m_round(fy); y++) { x = y < ky ? hx + (kx - hx) * (y - hy) / m_max(1, ky - hy) : kx + (fx - kx) * (y - ky) / m_max(1, fy - ky); X = m_round(m_round(aX) + x * aF - w / 2); for (i = 0; i < w; i++) dot(X + i, m_round(aY) + y, y >= m_round(fy) - 1 && hf !== undefined ? hf : m); }
}
function swing(T, p) { return m_sin(T + p); }

/* ---- the animals ---- */
var DRAW = {
  E: function (a, j, S, M, T) {
    var dy = 7 * j.d, y = -20 + dy, z = j.z > 0.5, p = { b: M.Eb, d: M.Ed, h: M.Eb, k: z ? M.Ed : M.Ek, e: M.Ee }, hy = y - 1 + m_round(2.4 * j.h), f = j.e;
    leg(-6, -9, 0.5, a, 2.6, 4, -0.6, M.Ed, M.Ed, 0, dy); leg(5, -9, 0.25, a, 2.6, 4, 0.6, M.Ed, M.Ed, 0, dy);
    chain(-12, y + 5, 100 + 14 * swing(T * 1.3, 1), 0, 4, 1.7, 1, 1, M.Ed); sq(TIP[0], TIP[1] + 1, 1, 2, M.Ek);
    bl(EB, p, -12, y); leg(-9, -9, 0, a, 2.6, 4, -0.6, M.Eb, M.Et, 0, dy); leg(3, -9, 0.75, a, 2.6, 4, 0.6, M.Eb, M.Et, 0, dy);
    chain(14, hy + 6, j.t0, j.t1, 8, 1.75, 4, 2, M.Eb, M.Ed); a.tip = [m_round(aX) + TIP[0] * aF, aY + TIP[1]];
    bl(EH, p, 7, hy); sq(14.5, hy + 9, 2, 1, M.Et); sq(15.5, hy + 10, 2, 1, M.Et); sq(17, hy + 10, 2, 1, M.Et); sq(18, hy + 9, 1, 1, M.Et);
    bl(EE, p, 11 - 8.4 * f, hy + 1, f); a.mz = [aX + 16 * aF, aY + hy + 8];
  },
  K: function (a, j, S, M, T) {
    var dy = 4 * j.d, y = -11 + dy, z = j.z > 0.5, p = { b: M.Kb, d: M.Kd, h: M.Kb, t: M.Kt, k: z ? M.Kd : M.Kk, e: M.Ke }, hy = y - 2 + m_round(2 * j.h);
    leg(-3, -5, 0.5, a, 2.2, 2, -0.5, M.Kd, M.Kd, 0, dy); leg(3.5, -5, 0.25, a, 2.2, 2, 0.5, M.Kd, M.Kd, 0, dy); if (j.d > 0.8) { sq(-2, -0.5, 5, 1, M.Kd); sq(6, -0.5, 6, 1, M.Kd); }
    chain(-7, y + 3, 120 + 26 * swing(T * 2.6, 0), 0, 3, 1.5, 1, 1, M.Kd);
    bl(KB, p, -7, y); leg(-5, -5, 0, a, 2.2, 3, -0.5, M.Kb, M.Ke, 0, dy); leg(2, -5, 0.75, a, 2.2, 3, 0.5, M.Kb, M.Ke, 0, dy);
    chain(9, hy + 5, j.t0, j.t1, 6, 1.25, 2, 2, M.Kb, M.Kd); a.tip = [m_round(aX) + TIP[0] * aF, aY + TIP[1]];
    bl(KH, p, 3, hy); bl(KE, p, 6 - 5 * j.e, hy + 2, j.e); a.mz = [aX + 10 * aF, aY + hy + 5];
  },
  G: function (a, j, S, M, T) {
    var dy = 12 * j.d, y = -21 + dy, p = { g: M.Ga, s: M.Gs, k: j.z > 0.5 ? M.Gd : M.Gk }, s = j.s, sh = 5 * s, hl, i;
    leg(-3, -13, 0.6, a, 3.4, 2, -0.8, M.Gd, M.Gk, 0, dy); leg(5, -13 + sh, 0.35, a, 3.4, 2, 0.5, M.Gd, M.Gk, 5 * s, dy); if (j.d > 0.75) { sq(-3, -0.5, 8, 2, M.Gd); sq(9, -0.5, 7, 2, M.Gd); }
    chain(-7, y + 4, 98 + 16 * swing(T * 1.7, 2), 0, 5, 1.6, 1, 1, M.Ga); sq(TIP[0], TIP[1] + 1, 1, 3, M.Gk);
    chain(5, y + 2 + sh, j.t0, j.t1, 8, 1.75, 5, 3, M.Ga, M.Gs); var ex = TIP[0], ey = TIP[1], an = TIP[2];
    bl(GB, p, -7, y, 1, sh); leg(-5, -13, 0.1, a, 3.4, 2, -0.8, M.Ga, M.Gk, 0, dy); leg(4, -13 + sh, 0.85, a, 3.4, 2, 0.5, M.Ga, M.Gk, -5 * s, dy);
    { i = j.o > 0.5 ? 2 : an > 12 ? 1 : 0; bl(GH[i], p, ex - 2, ey - (i === 2 ? 4 : 3)); a.mz = [aX + (ex + 5) * aF, aY + ey]; }
    if (S.ox > 0.5) { var bx = -2 + (m_sin(T * 0.23) > 0.3 ? 4 : 0), by = m_round(y - 1 + (bx > 0 ? -1 : 1) + sh * (bx + 7) / 13); if (j.t0 > -120) { sq(bx, by - 0.5, 3, 2, M.Xb); sq(bx + 1.5, by - 2, 2, 1, M.Xb); sq(bx + 3, by - 2, 1, 1, M.Xr); sq(bx - 2, by, 1, 1, M.Xb); } }
  },
  Z: function (a, j, S, M, T) { EQ(a, j, S, M, T, { w: M.Zw, k: M.Zk, d: M.Zd, m: M.Zk, e: j.z > 0.5 ? M.Zd : M.Ze }, ZB, ZN, -8, 0, 5, 6); },
  Y: function (a, j, S, M, T) { EQ(a, j, S, M, T, { w: M.Yw, k: M.Yk, d: M.Yd, m: M.Yk, e: j.z > 0.5 ? M.Yd : M.Ye }, YB, YN, -6, 1, 4, 5); },
  L: function (a, j, S, M, T) {
    var dy = 4 * j.d, y = -9 + dy, p = { a: M.La, m: M.Lm, b: M.Lb, w: M.Lb, k: M.Lk, e: M.Lk, r: M.Lr }, hy = y - 3 + m_round(3 * j.h), s = j.s, hx = 3, i = j.o > 0.5 ? 1 : j.z > 0.5 ? 2 : 0;
    chain(-8, y + 1 + 4 * s, 150 + 26 * swing(T * 0.9, 0) - 50 * a.g, -12, 5, 1.5, 1, 1, M.La); sq(TIP[0], TIP[1], 2, 2, M.Lm);
    leg(-4, -5, 0.5, a, 2.8, 2, -0.8, M.Ld, M.Ld, 0, dy + 3 * s); leg(4, -5, 0.25, a, 2.8, 2, 0.5, M.Ld, M.Ld, 0, dy);
    if (j.d > 0.7) { sq(-3, -0.5, 6, 2, M.Ld); sq(7, -0.5, 8, 2, M.Lb); }
    bl(LB, p, -8, y + 3 * s, 1, -3 * s); leg(-6, -5, 0, a, 2.8, 2, -0.8, M.La, M.Lb, 0, dy + 3 * s); leg(2, -5, 0.75, a, 2.8, 2, 0.5, M.La, M.Lb, 0, dy); if (s > 0.6) sq(-3, -0.5, 6, 2, M.La);
    bl(LH[i], p, hx, hy); a.mz = [aX + 11 * aF, aY + hy + 5];
  },
  W: function (a, j, S, M, T) {
    var s = j.s, dy = 3 * j.d, y = -8 + dy, p = { b: M.Wb, m: M.Wm, e: j.z > 0.5 ? M.Wd : M.We, t: M.Wt, k: M.Wk };
    leg(-3, -3, 0.5, a, 1.8, 1, 0, M.Wd, M.Wk, 0, dy); leg(3, -3 + 2 * s, 0.2, a, 1.8, 1, 0, M.Wd, M.Wk, 0, dy);
    if (a.g > 0.4) { chain(-6, y + 1, -80, 6 * swing(T * 5, 0), 4, 1.5, 1, 1, M.Wm); sq(TIP[0], TIP[1], 1, 2, M.Wm); } else chain(-6, y + 1, 105 + 24 * swing(T * 2.1, 0), 0, 3, 1.5, 1, 1, M.Wm);
    bl(WB, p, -6, y, 1, 2 * s); leg(-4, -3, 0, a, 1.8, 2, 0, M.Wb, M.Wk, 0, dy); leg(2, -3 + 2 * s, 0.7, a, 1.8, 2, 0, M.Wb, M.Wk, 0, dy);
    bl(WH[j.h > 0.5 ? 1 : 0], p, 3, y - 1 + 2 * s + m_round(1.6 * j.h)); a.mz = [aX + 9 * aF, aY + y + 4];
  },
  O: function (a, j, S, M, T) {
    var dy = 8 * j.d, y = -13 + dy, p = { b: M.Ob, w: M.Ow, p: M.Op, e: M.Ok }, w = j.w, i, f;
    leg(0, -8, 0.5, a, 4.4, 1, -1.6, M.Od, M.Ok, 0, dy); if (j.d > 0.7) sq(2, -0.5, 7, 1, M.Od);
    chain(2, y + 2, j.t0, j.t1, 6, 1.6, 2, 2, M.Op); var ex = TIP[0], ey = TIP[1]; bl(OH[TIP[2] > 20 ? 1 : 0], p, ex - 1, ey - 2); a.mz = [aX + (ex + 4) * aF, aY + ey];
    f = m_round(1.5 * swing(T * 2.2, 0) * (0.3 + a.g)); if (a.gust) f += 1; [0, 1, 2].forEach(function (q) { sq(-6 - q, y + 1 + q + f * q * 0.4, 3, 2, M.Ow); }); /* tail plumes */
    if (w > 0.25) WING(-3, y + 2, w * (0.85 + 0.35 * swing(T * 3.1, 2.4)), M.Ob, M.Ow);
    bl(OB, p, -5, y); leg(-1, -8, 0, a, 4.4, 1, -1.6, M.Op, M.Ok, 0, dy); if (w > 0.25) WING(0, y + 1, w * (0.85 + 0.35 * swing(T * 3.1, 0)), M.Ob, M.Ow);
  },
  C: function (a, j, S, M, T) {
    var y = -8, p = { a: M.Ca, w: M.Cw, r: M.Cr }, q = { g: M.Cg, k: M.Ck, w: M.Cw, r: M.Cr, e: j.z > 0.5 ? M.Cw : M.Ck }, fl = a.alt > 1.5, i;
    if (fl) { sq(-6, y + 2, 7, 1, M.Ck); } else { leg(0.5, -5, 0, a, 2.6, 1, -1, M.Ck, M.Ck, 0, 0); if (j.s < 0.5) leg(-1.5, -5, 0.5, a, 2.6, 1, -1, M.Ck, M.Ck, 0, 0); else sq(-1.5, -4, 2, 1, M.Ck); }
    if (j.w > 0.2) WING(-3, y, j.w * (fl ? swing(T * 9, 0) : 0.8 + 0.3 * swing(T * 4, 1.6)), M.Cw, M.Ck);
    if (j.w > 0.2) WING(-1.5, y, j.w * (fl ? swing(T * 9, 0.4) : 0.8 + 0.3 * swing(T * 4, 0)), M.Cw, M.Ck);
    chain(2, y, fl ? -25 : j.t0, 0, 4, 1.3, 2, 1, M.Ca); var ex = TIP[0], ey = TIP[1]; bl(CH_, q, ex - 2, ey - 5); a.mz = [aX, aY]; bl(CB, p, -4, y - 1);
  },
  H: function (a, j, S, M, T) {
    var dy = 0, y = -12, p = { b: M.Hb, p: M.Hp, e: M.Hk, k: M.Hk }, hy = y + 1 + m_round(5 * j.h), o = j.o, i;
    if (a.sk < 3) { leg(-4, -4, 0.5, a, 1.8, 3, 0, M.Hd, M.Hd, 0, 0); leg(4, -4, 0.2, a, 1.8, 3, 0, M.Hd, M.Hd, 0, 0); leg(-7, -4, 0, a, 1.8, 3, 0, M.Hb, M.Hp, 0, 0); leg(2, -4, 0.7, a, 1.8, 3, 0, M.Hb, M.Hp, 0, 0); }
    bl(HB, p, -9, y); if (o > 0.12) { /* the great yawn: the upper jaw swings up, the lower stays */ var u = m_round(7 * o), q = m_round(3 * o);
      sq(9, hy + 5, 9, 2, M.Hp); for (i = 0; i < 9; i++) { var ty = hy + 3 - m_round(u * i / 8); sq(5 + i, ty, 1, 3, M.Hb); sq(5 + i, (ty + hy + 5) / 2 + 0.5, 1, m_max(1, hy + 4 - ty - 1), M.Hm); } sq(12, hy + 4 - u + 2, 1, 2, M.Ht); sq(12, hy + 3, 1, 3, M.Ht); sq(9, hy + 3, 1, 2, M.Ht); sq(5, hy, 3, 2, M.Hb); sq(5, hy - 2, 1, 1, M.Hp); sq(6.5, hy, 1, 1, M.Hk); }
    else bl(HH, p, 4, hy); a.mz = [aX + 13 * aF, aY + hy + 3];
  } };
/* a wing: a fan of feathers, dark arm and pale tips or the other way round */
function WING(lx, ly, w, m, mt) { var i, L = 8, x, y; for (i = 0; i < 5; i++) { x = lx - 1.6 * i; y = ly - w * (L - i * 1.1); var n = m_max(1, m_round(m_abs(y - ly))), s; for (s = 0; s <= n; s++) sq(x - (i ? 0.5 : 0) * s / n * 2, ly + (y - ly) * s / n, 2, 1, s > n - 3 ? mt : m); } }
/* the two zebras share a build, not a coat */
function EQ(a, j, S, M, T, p, BD_, ND, lx, kid, L, nx) {
  var dy = L * j.d, s = j.s, n = BD_[0].length, y = -L - BD_.length + 1 + dy, h = j.h, i = h < 0.6 ? 0 : h < 1.4 ? 1 : 2, r = j.r, q; a.mz = [aX + (nx + 8) * aF, aY + y - 1 + i * 3];
  if (r > 0.3) { /* rolling: on its side, then on its back with the feet in the air */
    if (r < 0.65) { sq(-1, -3, n, 4, p.w); for (q = 0; q < n; q += 3) sq(lx + q + 1, -4, 1, 3, p.k); sq(lx + 2, -1, 5, 1, p.d); sq(3, -1, 5, 1, p.d); }
    else { var fr = BD_.slice().reverse(); bl(fr, p, lx, -6); for (q = 0; q < 4; q++) { var kx = lx + [1.5, 3.5, n - 4, n - 2][q], kk = 2.2 * swing(T * 6, q * 1.7); chain(kx, -6, -90 + kk * 9, kk * 9, 3, 1.6, 1, 1, q % 2 ? p.w : p.d); } }
    sq(nx + 1, -3, 5, 3, p.w); sq(nx, -2, 1, 3, p.k); sq(nx + 2, -3, 1, 3, p.k); sq(nx + 5, -2, 4, 2, p.w); sq(nx + 7, -2, 1, 2, p.k); sq(nx + 4, -3, 1, 1, p.e); return; }
  leg(lx + 3.5, -L, 0.5, a, 2.8, 2, -0.8, p.d, p.k, -4 * s, dy); leg(lx + n - 2.5, -L, 0.25, a, 2.8, 2, 0.5, p.d, p.k, 5 * s, dy); if (j.d > 0.8) { sq(lx + 4, -0.5, 6, 1, p.d); sq(nx, -0.5, 6, 1, p.d); }
  chain(lx, y + 1, 105 + (a.gust ? 52 : 0) * aF * -1 + 20 * swing(T * 2.4, lx), 0, 4, 1.4, 1, 1, p.w); sq(TIP[0], TIP[1] + 1, 1, 2, p.k);
  bl(BD_, p, lx, y); leg(lx + 1.5, -L, 0, a, 2.8, 2, -0.8, p.w, p.k, -5 * s, dy); leg(lx + n - 3.5, -L, 0.75, a, 2.8, 2, 0.5, p.w, p.k, 4 * s, dy); if (a.g < 0.5 || 1) { sq(lx + 1.5 - 2.5 * s, -L / 2 + dy / 2, 2, 1, p.k); sq(lx + n - 3.5 + 2 * s, -L / 2 + dy / 2, 2, 1, p.k); }
  bl(ND[i], p, nx - 4, y - 5 + (h > 1.7 ? 1 : 0) + (kid && i ? 0 : 0));
}

/* ---- what each pose asks of the joints ---- */
var G_ = {};
function POSE(n, ps, a, T, S) {
  var g = G_, u, c = T + a.ph; g.h = g.d = g.s = g.o = g.w = g.z = g.r = g.b = 0; g.e = 0.8; g.t1 = 0; g.t0 = 0; a.act = '';
  if (n === 'E' || n === 'K') { g.t0 = 84 + 6 * m_sin(c * 0.8); g.t1 = 3 + 3 * m_sin(c * 0.55); g.e = 0.86 + 0.14 * m_sin(c * 1.5); } else if (n === 'G') { g.t0 = -66; g.t1 = 1; } else if (n === 'O') { g.t0 = -78; g.t1 = -1; } else if (n === 'C') g.t0 = -70;
  if (ps === 'walk' || ps === 'stroll' || ps === 'follow' || ps === 'wade' || ps === 'trot') { if (n === 'E' || n === 'K') g.t0 = 78 + 8 * m_sin(a.ds * 0.35); if (n === 'Z' || n === 'Y') g.h = 0.3; if (n === 'G') g.t0 = -56 + 3 * m_sin(a.ds * 0.3); if (n === 'O') g.t0 = -66; if (n === 'H') g.h = 0.3; if (n === 'L') { g.h = 0.4; if (a.lev < 0.5 && a.x < 21) g.d = 0.75; } if (ps === 'wade') { g.t0 = 20; g.t1 = -6; } return; }
  switch (ps) {
    case 'spray': u = c % 6; if (u < 1.7) { g.t0 = 62; g.t1 = 5; g.h = 0.6; } else if (u < 5) { g.t0 = 8; g.t1 = -13; g.h = -0.3; g.e = 1.05; if (u > 2.3 && u < 4.8) a.act = 'spray'; } break;
    case 'bath': g.e = 0.8 + 0.28 * m_sin(c * 5); g.t0 = 10 + 20 * m_sin(c * 1.3); g.t1 = -16; g.b = m_max(0, m_sin(c * 3.2)) * 1.6; if (m_sin(c * 3.2) > 0.9) a.act = 'plop'; break;
    case 'browse': g.t0 = -60; g.t1 = 0; g.o = 1; u = m_sin(c * 0.8); if (u > 0.6) { g.t0 = -54; } break;
    case 'drink': if (n === 'G') { u = c % 14; if (u < 11.5) { g.s = 1; g.t0 = 58; g.t1 = 1; if (u > 1.5) a.act = 'sip'; } } else { g.h = 1; g.d = 0.35; g.o = m_sin(c * 5) > 0.4 ? 1 : 0; a.act = 'sip'; } break;
    case 'kneel': g.s = 1; g.h = 1; if (m_sin(c * 0.7) > 0.86) g.h = 0; break;
    case 'graze': g.h = 2; if (m_sin(c * 0.5) > 0.8) g.h = 0.8; break;
    case 'grass': g.h = 0.72 + 0.12 * m_sin(c * 2); break;
    case 'float': u = c % 9; g.h = 0; if (u > 7.6) a.act = 'dip'; break;
    case 'yawn': u = c % 6.5; g.o = smooth01(u, 0.4, 1.6) * (1 - smooth01(u, 4.4, 5.4)); break;
    case 'cover': g.t0 = 34 + 4 * m_sin(c * 0.7); g.t1 = 9; g.e = 1.05 + 0.04 * m_sin(c); break;
    case 'tuck': g.h = 0.8; g.t0 = 88; g.t1 = 8; g.e = 0.7; break;
    case 'rest': g.h = 0.9 + 0.2 * m_sin(c * 0.4); break;
    case 'toss': u = c % 3.4; if (u < 1.2) { g.t0 = 82; g.t1 = 4; g.h = 0.9; } else if (u < 2.5) { g.t0 = -50; g.t1 = -26; g.e = 1.1; if (u > 1.45 && u < 1.9) a.act = 'toss'; } break;
    case 'sweep': g.t0 = 74 + 24 * m_sin(c * 2.4); g.t1 = 4; g.h = 0.8; if (m_cos(c * 2.4) < -0.8) a.act = 'flick'; break;
    case 'flakes': g.t0 = -30 + 24 * m_sin(c * 1.6); g.t1 = -6; g.e = 1.05; g.b = m_max(0, m_sin(c * 2.4) - 0.6) * 3; break;
    case 'watch': g.t0 = n === 'E' ? 74 : 40 + 14 * m_sin(c * 0.8); g.t1 = n === 'E' ? 5 : -10; g.e = 1.06; break;
    case 'touch': u = m_sin(c * 0.9); g.t0 = 56; g.t1 = u > 0.3 ? 2 : 6; g.h = 0.5; break;
    case 'raise': g.t0 = -24 + 8 * m_sin(c * 1.1); g.t1 = -9; g.e = 0.95 + 0.16 * m_sin(c * 2); if (m_sin(c * 0.9) > -0.2) a.act = 'spout'; break;
    case 'flap': g.e = 0.92 + 0.26 * m_sin(c * 3); g.t0 = 60 + 18 * m_sin(c * 1.4); g.t1 = 4; break;
    case 'loom': g.t0 = 66 + 14 * m_sin(c * 0.6); g.t1 = -4; g.e = 1 + 0.12 * m_sin(c * 1.2); break;
    case 'brace': g.h = n === 'E' ? 0.7 : 1; g.e = 0.7 + 0.05 * m_sin(c * 4); g.t0 = 96; g.t1 = 6; g.s = n === 'E' ? 0 : 0.28; break;
    case 'sleep': g.z = 1; g.t0 = 88 + 2 * m_sin(c * 0.7); g.t1 = 2; g.e = 0.76; g.h = 0.5; if (n === 'K' || n === 'L') { g.d = 1; g.h = n === 'K' ? 0.6 : 1; g.t0 = 60; g.t1 = 22; } break;
    case 'lie': g.d = 1; if (m_sin(c * 0.6) > 0.94) g.o = n === 'L' ? 1 : 0; break;
    case 'sit': if (n === 'G') { g.d = 1; g.t0 = -72 + 4 * m_sin(c * 0.5); } else g.s = 1; break;
    case 'doze': g.d = 1; g.t0 = -78 + 2 * m_sin(c * 0.6); g.t1 = 2; g.z = 1; break;
    case 'roar': u = c % 7; g.h = -0.3; g.o = u > 1 && u < 3.6 ? 1 : 0; break;
    case 'prowl': g.h = 0.7; break;
    case 'shake': u = c % 4.2; if (n === 'G') { g.t0 = -50 + (u < 1.8 ? 22 * m_sin(c * 9) : 0); g.t1 = u < 1.8 ? 2 * m_sin(c * 9 + 1) : 0; } else g.h = 0.8 + (u < 1.8 ? 0.7 * m_sin(c * 8) : 0); if (u < 1.8) a.act = 'shake'; break;
    case 'stomp': u = (c * 0.9) % 1; g.b = 5 * m_sin(u * PI); g.t0 = -10; g.t1 = -14; g.e = 0.8 + 0.3 * m_sin(u * TAU); if (u < 0.12) a.act = 'plop'; break;
    case 'wallow': g.d = 1; g.h = 0.5 + 0.7 * m_sin(c * 1.7); if (m_sin(c * 2.3) > 0.8) a.act = 'mud'; break;
    case 'hop': u = (c * 1.1) % 1; g.b = 3.4 * m_sin(u * PI); g.w = 0.9; g.t0 = -60 + 24 * m_sin(c * 3); break;
    case 'duck': g.d = 1; g.t0 = 9 + 3 * m_sin(c * 0.8); g.t1 = 1; break;
    case 'dance': g.w = 1; if (n === 'O') { g.d = 0.3 + 0.2 * m_sin(c * 1.6); g.t0 = -78 + 26 * m_sin(c * 1.6); g.t1 = 8 * m_cos(c * 1.6); } else { u = (c * 0.6) % 1; g.b = u < 0.5 ? 8 * m_sin(u * TAU) : 0; g.w = u < 0.5 ? 1.1 : 0.7; g.t0 = u < 0.5 ? -80 : -30; } break;
    case 'peck': u = m_sin(c * 0.9); if (u > -0.3) { g.t0 = 52; g.t1 = 5; g.d = 0.15; } break;
    case 'race': g.w = 0.2; g.t0 = -58; break;
    case 'roll': u = c % 11; g.d = u < 9 ? 1 : 0; g.r = u > 0.9 && u < 8.2 ? 1 : 0; if (g.r && m_sin(c * 6) > 0.2) a.act = 'dust'; break;
    case 'slip': u = c % 4.6; if (u < 1.9) { g.s = 1; g.d = 0.6; g.h = 0.2; if (u < 0.35) a.act = 'plop'; } else g.h = u < 3.4 ? 1.2 : 0; break;
    case 'strut': u = m_sin(c * 0.7); if (u > 0.5) g.t0 = 30; break;
    case 'oneleg': g.s = 1; g.z = 1; g.t0 = -84; break;
    case 'look': g.h = 0; if (n === 'G') { g.t0 = -70 + 4 * m_sin(c * 0.5); } break;
    case 'chase': g.t0 = 0 + 22 * m_sin(c * 2.2); g.t1 = -8; g.e = 1.05; break;
  }
}
var LANE = { G: 48, O: 48, Z: 49, E: 50, Y: 51, L: 51, K: 52, W: 52, C: 53, H: 52 }, SPD = { G: 15, O: 34, Z: 19, E: 12, Y: 21, L: 13, K: 14, W: 20, C: 28, H: 10 }, HALF = { G: 16, O: 14, Z: 16, E: 24, Y: 14, L: 14, K: 15, W: 13, C: 12, H: 18 }, PAT = { G: 0.9, O: 0.2, Z: 0.45, E: 0.7, Y: 0.1, L: 0.05, K: 0.3, W: 0.6, C: 0.8, H: 1.1 }, ORD = 'GOZEYLKWCH', RST = 'hdsoewzrb', JN = ['h', 'd', 's', 't0', 't1', 'e', 'o', 'w', 'z', 'r', 'b'];
var RSP = { E: 9, K: 11, stroll: 5, follow: 5.4, wade: 6, trot: 21, race: 25, chase: 15, prowl: 7 };
function LY(x, lev) { if (lev > 0.5) return x < 18 ? 37 : x < 22 ? 37 + (x - 18) * 1.25 : x < 26 ? 42 : x < 31 ? 42 + (x - 26) * 1.8 : 51; return x < 20 ? 49 : 49 + clamp((x - 20) / 11, 0, 1) * 2; }
/* the lion is on his way out along the rock: everyone else keeps off that side until he is gone */
function LBUSY(S) { var l = S.A.L; return l.md && (((PL[S.sh].L || LDEF)[0] === 'top' ? 1 : 0) !== l.lev) && l.x > -12; }
function LWAY(S) { for (var i = 0; i < 10; i++) { var d = S.A[ORD.charAt(i)]; if (d !== S.A.L && d.md === 2 && d.x < 34) return true; if (d.md === 0 && d.want && d.wt > -9 && (d.want[0].length ? d.want[0][0] : d.want[0]) < 58 && ORD.charAt(i) !== 'C') return true; } return false; }
function who(n, S, k) {
  var a = S.A[n], j = a.j, dt = k.dt, pl = PL[S.sh][n], ps, x0, x1, ty, tx, mv = 0, sp = SPD[n], d, i, h, T = S.T, leave = false, wl;
  if (!pl) { if (n === 'H') pl = a.pd || (a.pd = [66, 'sub', 1]); else if (n === 'L') pl = LDEF; else pl = null; }
  if (pl !== a.want) { a.want = pl; a.wt = a.md === 0 ? PAT[n] * 0.5 : PAT[n]; }
  if (a.want !== a.pl) { a.wt -= dt; if (a.wt <= 0 && a.md === 0 && a.want && a.wt > -9) { /* waits outside until those leaving on that side are gone */ x0 = (a.want[0].length ? a.want[0][0] : a.want[0]) < 58; if (x0 && (LBUSY(S) || S.A.L.md === 2 && S.A.L.x > -13.4 && S.A.L.x < 6)) return; for (i = 0; i < 10; i++) { d = S.A[ORD.charAt(i)]; if (d !== a && d.md && (!d.want && (d.out ? d.out < 0 : d.x < 60) === x0 || x0 && ORD.charAt(i) === 'L' && d.lev < 0.5 && d.x > 20)) return; } } if (a.wt <= 0) { a.pl = a.want; if (a.md === 3) a.md = 1; if (a.md === 0 && a.pl) { /* comes in over the nearer edge */ x0 = a.pl[0].length ? a.pl[0][0] : a.pl[0]; a.dir = x0 < 58 ? 1 : -1; if (n === 'C') a.dir = -1; a.fs = a.hs = a.dir; a.x = a.dir > 0 ? -HALF[n] : 128 + HALF[n]; a.y = LANE[n]; a.md = 2; } } }
  pl = a.pl; if (!pl) { leave = true; if (a.md === 0) return; }
  ps = pl ? pl[1] : 'walk'; x0 = pl ? pl[0] : 0; x1 = x0; if (x0.length) { x1 = x0[1]; x0 = x0[0]; } ty = pl && n !== 'L' && pl[3] || LANE[n]; if (n === 'H' && pl && !pl[3]) ty = 58;
  if (a.md === 1) { POSE(n, 'walk', a, T, S); if (j.d < (n === 'L' && a.lev < 0.5 && a.x < 21 ? 0.8 : 0.2) && j.r < 0.2 && j.s < 0.25) a.md = 2; }
  if (a.md === 2) {
    if (leave) { if (a.out === 0) a.out = a.x < (typeof (PL[S.sh].L || LDEF)[0] === 'string' ? 60 : 44) ? -1 : 1; tx = a.out < 0 ? -HALF[n] - 2 : 130 + HALF[n]; if (a.out < 0 && a.x > 20 && LBUSY(S)) tx = undefined; sp *= n === 'O' || n === 'C' ? 1 : 1.35; } else { a.out = 0; tx = clamp(a.x, x0, x1); }
    /* the lion changes between slab and hollow behind the edge of the picture, and crosses the plain only when the way is free */
    if (n === 'L') { h = pl[0] === 'top' ? 1 : 0; if (h !== a.lev) { tx = -15; if (a.x < -14.6) { a.lev = h; tx = -14; } } else if (a.x < -13.5 && (a.hold += dt) < 10 && LWAY(S)) tx = undefined; else { tx = pl[0] === 'top' || pl[0] === 'den' ? 7 : tx; if (tx > 20 && a.x < 9 && a.x > 6 && (a.hold += dt) < 9) for (i = 0; i < 10; i++) { d = S.A[ORD.charAt(i)]; if (d !== a && d.md && d.sk < 6 && d.x < tx + 26) { tx = 7.5; break; } } } }
    if (m_abs(a.x - tx) < 0.3 && (n === 'L' || m_abs(a.y - ty) < 0.3)) { if (leave) { a.md = 0; a.out = 0; return; } if (n !== 'L' || h === a.lev && (tx !== 7.5)) { a.md = 3; a.hold = 0; a.t = 0; } }
  }
  if (a.md === 3) { tx = a.x; if (pl[0].length && n !== 'L' || n === 'L' && ps === 'prowl') { if (a.x >= x1 - 0.4) a.go = -1; if (a.x <= x0 + 0.4) a.go = 1; tx = a.go > 0 ? x1 : x0; sp = RSP[ps] || sp;
      if (ps === 'follow') { d = S.A.E; tx = clamp(d.x + 23, x0, x1); if (m_abs(tx - a.x) < 1.2) tx = a.x; sp = m_abs(tx - a.x) > 5 ? 11 : 5.2; } }
    a.t += dt; }
  if (a.md === 2 || a.md === 3) {
    if (tx !== undefined && (m_abs(tx - a.x) > 0.05 || n !== 'L' && a.md === 2 && m_abs(a.y - ty) > 0.2)) { d = m_abs(tx - a.x) > 0.05 ? (tx > a.x ? 1 : -1) : a.dir; if (n === 'W' && ps === 'hole' && a.md === 3) d = a.dir; if (d !== a.dir && a.tn <= 0) { a.dir = d; a.tn = 0.55; } if (a.tn < 0.12 && a.dir === d) { h = m_min(m_abs(tx - a.x), sp * dt); i = m_abs(tx - a.x); a.x += d * h; a.ds += (h > 0.01 ? h : sp * dt * 0.4) * (d === a.dir ? 1 : -1); if (n !== 'L') { ty -= a.y; a.y += i > 3 ? ty * m_min(1, h / i) : clamp(ty, -7 * dt, 7 * dt); } mv = 1; } }
    else if (a.md === 3 && pl[2] !== a.dir && !pl[0].length | n === 'L' && ps !== 'prowl' && pl[2] !== a.dir) { if (a.tn <= 0) { a.dir = pl[2]; a.tn = 0.55; } }
  }
  if (n === 'L') a.y = LY(a.x, a.lev); else if (a.md === 3 && !mv) a.y = ap(a.y, ty, dt * 4);
  /* turning: the head goes first, the body follows, narrow in the middle of the turn */
  a.tn = m_max(0, a.tn - dt); a.hs = ap(a.hs, a.dir, dt * 6); a.fs = ap(a.fs, a.dir, dt * 4.4); a.g = ap(a.g, mv, dt * 4); a.mv = mv; a.gust = S.wd > 0.3;
  /* backing into the burrow */
  a.bk = ap(a.bk, n === 'W' && a.md === 3 && ps === 'hole' && a.dir < 0 && a.fs < -0.9 ? 11 : 0, dt * 7); if (a.bk > 0 && a.bk < 11) { a.ds -= dt * 7; a.g = m_max(a.g, 0.8); if (a.md === 2) a.x -= 0; }
  if (a.bk > 0.2 && a.md !== 3) { a.x = m_min(a.x, 92); }
  wl = a.md === 3 && a.tn <= 0; if (a.md !== 1) POSE(n, wl ? ps : 'walk', a, T, S); if (!wl) a.act = '';
  if (n === 'C') { d = a.md === 2 ? m_abs(tx - a.x) : 0; a.alt = a.md === 2 && (d > 6 || a.alt > 0.5) ? ap(a.alt, m_min(leave ? 34 : 30, leave ? 34 : d * 0.7), dt * 22) : ap(a.alt, 0, dt * 22); if (a.alt > 1.5) G_.w = 1.2; }
  h = 1 - m_exp(-dt * (n === 'E' || n === 'H' ? 5 : n === 'G' ? 4.5 : 7)); if (/shake|sweep|stomp|hop/.test(ps)) h = 1 - m_exp(-dt * 13); for (i = 0; i < 11; i++) { d = JN[i]; if (d === 'b') j.b = wl ? j.b + (G_.b - j.b) * (1 - m_exp(-dt * 22)) : j.b * (1 - m_min(1, dt * 12)); else if (d === 'd' || d === 'r') j[d] = ap(j[d], G_[d], dt * 2.2); else j[d] += (G_[d] - j[d]) * h; }
  /* how deep it stands in the pool */
  h = shore(a.x, S.lv); d = clamp((a.y - h) * 0.7, 0, 1); if (n === 'H') { i = a.md === 3 ? (ps === 'sub' ? 22 : ps === 'yawn' ? 4.4 : ps === 'float' ? (a.act === 'dip' ? 11 : 8.4) : 0) : ps === 'sub' ? 10 : 8; if (ps === 'float' && S.wi === 9) i = 11; a.hsk = ap(a.hsk, i, dt * 7); a.sk = a.hsk * d; } else a.sk = clamp((a.y - h - 0.4) * 2, 0, n === 'E' ? 5 : 2.4);
}
var LDEF = ['den', 'lie', 1];
function show(n, S, M) {
  var a = S.A[n], f, y; if (a.md === 0) return; if (n === 'H' && a.sk > 13) return; f = a.fs; y = m_abs(f); aF = (y > 0.8 ? 1 : y > 0.42 ? 0.7 : 0.4) * (f >= 0 ? 1 : -1); aX = m_round(a.x + a.bk); aR = a.x + a.bk - aX; y = m_round(a.y); aC = a.sk > 0.6 ? y + 1 : 99; aY = y + 1 + m_round(a.sk) - m_round(a.j.b + (a.alt || 0)); DRAW[n](a, a.j, S, M, S.T);
  if (aC < 99 && a.j.b < 2) { f = { E: 13, K: 8, H: 12 }[n] || 8; for (y = -f; y <= f + (n === 'H' ? 2 : 0); y++) if (hsh(y * 3.1 + m_floor(S.T * 2.2)) > 0.22) zs(aX + y * (aF > 0 ? 1 : -1), aC + (m_abs(y) > f - 3 ? -1 : 0), M.wl); }
  aC = 99;
}
/* ---- sky ---- */
/* fair-weather clouds: two sheets with stepped tops on one flat foot; [half width, steps of the back sheet, steps of the front sheet], a step is [from, height] */
var FCL = [[13, [[-8, 5], [-5, 8], [-1, 10], [4, 7], [7, 5], [10, 0]], [[-13, 2], [-10, 4], [-6, 6], [-2, 5], [2, 7], [6, 5], [9, 3], [12, 2], [14, 0]]],
  [12, [[-6, 5], [-3, 7], [1, 6], [4, 8], [8, 5], [10, 0]], [[-12, 2], [-9, 4], [-5, 3], [-1, 5], [4, 6], [7, 4], [10, 2], [13, 0]]],
  [7, [[-4, 3], [-2, 5], [2, 4], [4, 0]], [[-7, 2], [-4, 3], [-1, 2], [2, 3], [5, 2], [8, 0]]]];
function fcl(cx, cy, d, M) { [d[1], d[2]].forEach(function (s, k) { for (var i = 0; i < s.length - 1; i++) for (var x = s[i][0]; x < s[i + 1][0]; x++) { zr(cx + x, cy - s[i][1], 1, s[i][1], k ? M.cl1 : M.cl3); if (k) { if ((x + 40) % 11 > 2) zr(cx + x, cy - 1, 1, 1, M.cl2); if (s[i][1] > 4 && x > s[i][0]) zr(cx + x, cy - 2, 1, 1, M.cl2); } } }); }
/* wind streaks: torn ribbons that sway and tear as they fly */
function streak(X, y, w, sd, T, M) { for (var i = -w; i <= w; i++) { var u = 1 - m_abs(i) / w, v = torn(i * 0.33 + sd + T * 0.35) + torn(i * 0.8 + sd * 2 - T * 0.2) * 0.5, h = m_round(u * 3.2 + v * 1.3 - 0.4), t = m_round(y + 2.1 * m_sin(i * 0.13 + T * 0.55 + sd) + i * -0.06); if (h < 1) continue; zr(X + i, t, 1, h, M.cl1); if (h > 1) zr(X + i, t + h - 1, 1, 1, M.cl2); } }
/* overcast: three whole torn sheets one behind the other; every weather hangs them its own way: [hang, slope, wave, tear, belly, zigzag] */
var CLD = { 1: [[20, 0.13, 0.8, 0.8, 0, 0], [11, -0.05, 1.4, 0.8, 0, 0], [5, 0.03, 1, 0.7, 0, 0]], 2: [[25, 0.06, 1, 1, 0, 0], [16, -0.08, 1.2, 1, 0, 0], [7, 0.04, 1.4, 1, 0, 0]], 4: [[27, -0.17, 0.8, 2, 0, 0], [19, -0.2, 0.8, 2, 0, 0], [10, -0.13, 1, 1.6, 0, 0]],
  8: [[31, -0.03, 0.8, 1, 0, 0], [22, 0.04, 1, 1.1, 0, 0], [12, -0.02, 1, 1, 0, 0]], 9: [[20, 0.18, 0.8, 1, 0, 0], [12, 0.12, 1, 1.1, 0, 0], [3, 0.09, 1, 1, 0, 0]], 10: [[23, 0.02, 0.6, 2.2, 0, 2], [14, 0.03, 0.8, 2, 0, 2], [7, -0.02, 0.8, 1.8, 0, 1]] }, CL0 = [-18, 0, 1, 1, 0, 0], CLP = [new Float64Array(6), new Float64Array(6), new Float64Array(6)];
function CLOUDS(Q, T, M) { var l, i, j, a, w; for (l = 0; l < 3; l++) { a = CLP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = CLD[i] ? CLD[i][l] : CL0; for (j = 0; j < 6; j++) a[j] += Q[i] * w[j]; } } CLSH(CLP[0], T * 0.6 + 10, 0.041, 41, M.ov3, M.of); CLSH(CLP[1], T * 0.9 + 70, 0.057, 33, M.ov, M.of2); CLSH(CLP[2], T * 1.3 + 150, 0.049, 27, M.ov2, M.of3); }
function CLSH(a, dr, f, per, m, me) { if (a[0] < -9) return; var x, y, v, b, i, d = DD[m], z; for (x = 0; x < W; x++) { v = x + dr; z = torn(v * 0.17 + per * 5) * 0.8; b = m_round(a[0] + a[1] * (x - 64) + a[2] * (m_sin(v * f) + 0.6 * m_sin(v * f * 2.3 + 1)) + a[3] * (torn(v * 0.5) + 0.55 * torn(v * 1.4 + per)) + a[5] * z); if (b > 40) b = 40; for (y = 0, i = pI(x, 0); y < b; y++, i += ST) if (DD[B[i]] <= d) B[i] = y < b - 1 ? m : me; } }

/* ---- land ---- */
/* flat-topped acacia crown: tiers of leaf with an uneven cut edge; [middle, half width, y of the flat foot, height, seed] */
var CRN = [[117, 25, 27, 5.4, 5], [106, 12, 23.5, 3, 57], [121, 17, 23, 5.4, 31], [125, 12, 17.4, 3.2, 77]];
function crown(x0, hw, y, h, sd, sw, m, m2) { var i, u, t, b, X; for (i = -hw; i <= hw; i++) { u = m_abs(i) / hw; t = h * 1.35 * (1 - m_pow(u, 3.2)) + 0.9 * torn(i * 0.55 + sd); b = 0.7 * torn(i * 0.8 + sd * 3) + (u > 0.8 ? -1 : 0); X = m_round(x0 + i + sw); if (t < 0.6) t = 0.6; zr(X, m_round(y - t), 1, m_max(1, m_round(y + b) - m_round(y - t)), m); zr(X, m_round(y + b) - 1, 1, 1, m2); } }
function TREE(S, M, k) { var w = k.wf * 5 * (0.25 + S.wd) + m_sin(S.wv * 0.5) * (0.35 + S.wd * 1.1 + S.G[4] * 0.6), i, c;
  zp([[118, 55], [122, 55], [121, 45], [119 + w * 0.2, 37], [116.5 + w * 0.2, 37], [117.5, 46]], M.tr); zr(116, 54, 8, 1, M.tr); zl(119, 38, 104 + w * 0.7, 28, M.tr, 2); zl(119, 39, 129 + w * 0.7, 26, M.tr, 2); zl(118 + w * 0.2, 38, 116 + w * 0.8, 24, M.tr, 1); zl(112 + w * 0.4, 33, 112 + w * 0.7, 27, M.tr, 1);
  for (i = 0; i < 4; i++) { c = CRN[i]; crown(c[0], c[1], c[2], c[3], c[4], w * (1 + (28 - c[2]) * 0.03), M.lf, i ? M.lf : M.lf2); } S.tw = w; }
function LAND(M) {
  var i, x; zr(0, 0, W, H, M.sky);
  /* the mountain: a broad shoulder, a long flat summit, old snow with tongues */
  zp([[-8, 42], [10, 38.6], [20, 34], [28, 27.6], [34, 21.4], [38, 17.6], [40.5, 16.4], [43, 18.4], [48, 19], [52, 17], [55, 13.6], [57.5, 15], [60, 19], [65, 25], [72, 31], [82, 36], [94, 39.4], [108, 42]], M.p1s); zp([[55, 13.6], [57.5, 15], [60, 19], [65, 25], [72, 31], [82, 36], [94, 39.4], [108, 42], [52, 42], [57, 34], [50, 28], [54, 21]], M.p1); zp([[40.5, 16.4], [43, 18.4], [46, 19], [45, 25], [47, 32], [42, 27], [40, 21]], M.p1);
  zp([[29, 26.6], [34, 21.4], [38, 17.6], [40.5, 16.4], [43, 18.4], [48, 19], [52, 17], [55, 13.6], [54, 21], [51, 26], [48, 23.5], [44, 29.5], [41, 24], [37, 28], [34, 24.6], [30, 28]], M.p1d); zp([[55, 13.6], [57.5, 15], [60, 19], [64, 24], [61.5, 24], [60.5, 28.5], [58, 24.5], [55.5, 31], [53, 25.5], [52, 24], [54, 20]], M.p1c); zp([[40.5, 16.4], [43, 18.4], [47, 19], [46, 23], [43.6, 25.4], [41.6, 21]], M.p1c);
  zh(function (x) { return 40 - 0.8 * m_sin(x * 0.05 + 2); }, M.pb); for (i = 0; i < 9; i++) zr([4, 33, 58, 74, 95, 18, 47, 88, 112][i], 41 + i % 3, [16, 11, 9, 14, 12, 9, 13, 8, 12][i], 1, M.pb2);
  [[29, 8, 11], [101, 7, 9], [75, 4, 5]].forEach(function (a, i) { zr(a[0], 42 - a[1], 1, a[1], M.ac); if (i < 2) { zl(a[0], 42 - a[1] * 0.4, a[0] - a[2] * 0.3, 42 - a[1] + 1, M.ac); zl(a[0], 42 - a[1] * 0.4, a[0] + a[2] * 0.3, 42 - a[1] + 1, M.ac); } crown(a[0], a[2] >> 1, 43 - a[1], 1.6, i * 40 + 9, 0, M.acl, M.acl); });
  zh(function (x) { return 44 - 0.7 * m_sin(x * 0.07 + 1); }, M.pl); for (i = 0; i < 12; i++) zr([26, 44, 61, 80, 93, 109, 35, 54, 72, 87, 102, 119][i], 45 + i % 4, [7, 10, 6, 9, 8, 7, 11, 7, 9, 6, 10, 8][i], 1, M.pl2);
  zh(function (x) { return 49.6 + 0.6 * m_sin(x * 0.11); }, M.gr); for (x = 0; x < W; x++) zs(x, m_round(49.6 + 0.6 * m_sin(x * 0.11)), M.ge); [[6, 60, 9], [98, 57, 7], [112, 59, 9], [18, 54, 6], [103, 62, 12], [100, 53, 6]].forEach(function (d) { zr(d[0] - d[2], d[1], d[2] * 2, 1, M.gp); });
  /* the lion's rock: a slab on two blocks with a dry hollow under it, and a step */
  zp([[-2, 38], [20, 38], [21, 42], [26, 42], [29, 46], [30, 51], [-2, 51]], M.rk); zr(1, 41, 18, 9, M.hol); zp([[19, 41], [22, 42], [21, 51], [17, 51]], M.rks); zr(22, 42, 5, 1, M.rkt); zl(25, 46, 28, 50, M.rks); zr(1, 49, 17, 1, M.gp);
}
/* the slab lies over whoever is in the hollow */
function SLAB(M) { zp([[-2, 38], [17, 38], [20, 38.5], [21, 40], [18, 41], [11, 41.4], [5, 41], [1, 42], [1, 51], [-2, 51]], M.sla); zr(0, 38, 19, 1, M.slt); }
function BURROW(M) { zp([[95, 53.5], [98, 48.6], [103, 48], [106, 50], [106, 53.5]], M.bkh); zp([[99.5, 54], [100.5, 49.5], [103, 46.4], [106, 47.4], [109, 45.8], [111, 48], [114, 50], [117, 54]], M.bk); zp([[100.8, 49], [103, 46.4], [106, 47.4], [109, 45.8], [111, 48], [114, 50], [109.4, 47.6], [106, 49], [103.4, 48]], M.bkt); }
function POOL(S, M) {
  var x, t, y, lv = S.lv, ic = S.G[10], ed, q, w; for (x = 14; x < 104; x++) { t = shore(x, lv + 0.28); if (t < 90) { t -= 0.8; for (y = m_round(t); y < 64; y++) zs(x, y, M.mud); } }
  for (x = 14; x < 104; x++) { t = shore(x, lv); if (t > 63) continue; y = m_round(t); q = torn(x * 0.47 + 3) + 0.5 * torn(x * 1.7); ed = ic < 0.3 || q < 0.15 - 0.1 * ic ? 0 : q > 0.75 ? 2 : 1; w = m_round(t); for (; y < 64; y++) zs(x, y, y - w < ed ? M.ice : M.wat); }
  if (ic > 0.3) [[31, 2, 3], [44, 3, 4], [58, 2, 3], [73, 3, 5], [84, 2, 3]].forEach(function (d) { for (x = d[0]; x < d[0] + d[2] * ic; x++) { y = m_round(shore(d[0], lv)) + d[1]; if (y < 63 && shore(x, lv) < y) zs(x, y, M.ice); } });
}
/* front grass, bending in waves */
function GRASS(S, M, k) { var i, x, h, l, w = S.wd, s; for (i = 0; i < 26; i++) { x = i < 17 ? 90 + i * 2.35 : (i - 17) * 2; s = i < 17 ? 1 : 0.42; h = (4 + hsh(i * 3.3) * 5) * s * clamp(0.35 + i * 0.12, 0.35, 1); if (i >= 17) h = 2 + hsh(i * 3.3) * 2; l = (k.wf * 6 + 0.5) * (0.45 + 0.55 * m_sin(S.wv * 0.7 - x * 0.09)) * h / 8 * (1 + w) + S.P[4] * 1.6; if (S.G[3] > 0.5) h *= 0.7; for (var q = 0; q <= h; q++) { var X = x + l * m_pow(q / m_max(h, 1), 1.6); zr(X, 63 - q, q < h * 0.5 ? 2 : 1, 1, q > h - 1.6 ? M.fg2 : M.fg); } } }

/* ---- the whole picture ---- */
function SCENE(k, S, M) {
  var Q = S.W, w3 = k.w3, dt = k.dt, T = S.T, i, x, y, u, q, off = W3.strip, P = S.P, G = S.G, pg = S.wi, n, j; EDGE_ = EDGE; EDGE = LGE;
  k.sa = E7 + 0.6 * smooth01(G[3], 0, 1);
  hour(S, w3); S.sh = pg + 12 * S.H; S.lv += clamp(LEV[pg][S.H] - S.lv, -dt / 22, dt / 14);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1);
  /* the sun by day right of the summit; in the evening it sinks behind the plain beside the mountain; the moon climbs the same way */
  x = 84; var d = S.dfa === undefined ? 1 : S.dfa, ho = Q[1] + Q[2] + Q[8] + Q[10] + Q[4] + Q[9], up = 11 - 5 * smooth01(ho, 0.2, 1); u = ho + Q[11] * w3[1]; y = up * w3[0] + 32 * w3[1] + 74 * w3[2] + 30 * w3[1] * u + 38 * w3[0] * Q[11]; j = 6 + 7 * smooth01(1 - w3[0], 0, 0.7); if (d > 0.2 && y < 60 && ho < 0.97) { ze(x, y, (j + 3.6) * d, (j + 3.6) * d, M.mo2); ze(x, y, j * d, j * d, M.moon); }
  y = up + 54 * (1 - smooth01(w3[2], 0.45, 1)) + 38 * Q[11] * w3[2]; if (d > 0.2 && y < 58 && ho < 0.97) { ze(80, y, 9.4 * d, 9.4 * d, M.mo2); ze(80, y, 6 * d, 6 * d, M.moon); }
  if (!off) { [[79, 29, 0, 6], [15, 29, 1, 6], [64, 10, 2, 6], [14, 29, 1, 3]].forEach(function (d, i) { var a = Q[d[3]]; if (a < 0.03) return; fcl(m_round(d[0] + [6, 7, 9, 5][i] * m_sin(T * [0.11, 0.085, 0.06, 0.05][i] + i * 2) + (1 - smooth01(a, 0, 1)) * (d[0] > 58 ? 92 : -92)), d[1], FCL[d[2]], M); });
    if (Q[5] > 0.03) [[21, 24, 5.5, 45, 3], [26, 18, 7, 150, 19], [22, 17, 6, 112, 41], [30, 15, 4.5, 90, 57], [25, 16, 6.5, 5, 77]].forEach(function (d) { streak(m_round((d[3] + T * d[2]) % 190 - 30 - (1 - smooth01(Q[5], 0, 1)) * 200), d[0], d[1], d[4], T, M); });
    CLOUDS(Q, T, M); }
  /* morning mist lies in long banks over the plain */
  S.mi += dt * (1.6 + k.wf * 6); u = Q[7]; if (u > 0.02) [[M.mi1, 33, 1, 0], [M.mi2, 39, -0.7, 60], [M.mi3, 44, 1.4, 120]].forEach(function (m) { for (x = 0; x < W; x++) { var v = x - S.mi * m[2] + m[3], top = m_round(m[1] + (1 - u) * 28 - 1.7 * m_sin(v * 0.047) - 1.1 * m_sin(v * 0.101 + 1)); for (y = top; y < 51; y++) zs(x, y, m[0]); } });
  POOL(S, M); BURROW(M); SLAB(M); TREE(S, M, k);
  for (i = 0; i < 10; i++) who(ORD.charAt(i), S, k); for (i = 0; i < 10; i++) show(ORD.charAt(i), S, M);
  /* ostrich feather on the wind */
  S.fe = ap(S.fe, pg === 5 && !S.H && S.A.K.md === 3 ? 1 : 0, dt / 2.5); if (S.fe > 0.01) { q = S.A.K; x = q.x + 17 * q.dir; S.fx += (x - S.fx) * m_min(1, dt * 2.4); if (S.fe < 0.05 && S.fe > 0) S.fx = -8; y = 36 + 3 * m_sin(T * 2.1) - 34 * (1 - S.fe); x = m_round(S.fx + (S.fe < 1 && q.md !== 3 ? (1 - S.fe) * 90 : 0)); y = m_round(y); u = m_sin(T * 2.6) > 0 ? 1 : 0; [[-3, 1 + u], [-2, u], [-1, 0], [0, 0], [1, 0], [2, 0], [3, -1 + (1 - u)], [4, -1 - u]].forEach(function (p, i) { zr(x + p[0], y + p[1], 1, i > 1 && i < 6 ? 3 : 2, M.Cw); }); zr(x - 5, y + 2 + u, 2, 1, M.Ow); }
  GRASS(S, M, k);
}

/* ---- light laid over the paper ---- */
var EDGE_ = null, CAP = null, WTR = null, GND = null, ANI = null, SKYM = null, RBC = RB.map(function (c) { return C(c); }), SINT = new Float32Array(256), MW = null; for (var si = 0; si < 256; si++) SINT[si] = m_sin(si * TAU / 256);
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 12, i = pI(0, 12); y < 58; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q]) continue; d = DD[q]; a = DD[B[i - ST]] < d - 0.02 ? 0.9 : DD[B[i - 2 * ST]] < d - 0.02 ? 0.45 : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
/* animals and rock catch the light on the side it comes from */
function L_LIT(gx, c, u) { var x, y, i, d, s; for (y = 14, i = pI(0, 14); y < 62; y++, i += ST - W) for (x = 0; x < W; x++, i++) { d = DD[B[i]]; if (d < 4.45 || d > 5.1) continue; s = x < gx ? 1 : -1; if (DD[B[i + s]] < d - 0.3) blend((y * W + x) * 3, c, u); else if (DD[B[i - ST]] < d - 0.3) blend((y * W + x) * 3, c, u * 0.8); } }
function L_SUN(S, a) { var x, y, o, d, q; for (y = 30; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { d = DD[B[pI(x, y)]]; if (d < 0.95 || y < 40 && d > 4.4) continue; q = 1 - a * (1 - SUNV(S, x, y)); fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } }
function SUNV(S, x, y) { return smooth01(m_sin((x - (y - 40) * 0.8 - S.T * 8) * TAU / 112), -0.35, 0.25); }
/* gusts run over the grass as pale waves */
function L_GUST(S, u, c) { var x, y, q, v; for (y = 40; y < 50; y++) for (x = 0; x < W; x++) { q = B[pI(x, y)]; if (GND[q] !== 2) continue; v = SINT[m_floor((x + (y - 40) * 1.6 - S.wv * 5) * 5.2 + 12 * SINT[m_floor(x * 3 + y * 17) & 255]) & 255]; if (v > 0.35) blend((y * W + x) * 3, c, u * (v - 0.35)); } }
function L_FOG(c, Q7, T, lo) { var x, y, o, q, d, j, a; for (y = 14; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { d = DD[B[pI(x, y)]]; if (d < 0.9) continue; j = 3 * SINT[m_floor(x * 2 + T * 5) & 255] + 2 * SINT[m_floor(x * 5 - T * 8) & 255]; a = d < 1.3 ? 0.3 : d < 2.4 ? 0.3 : d < 4.1 ? 0.24 : d < 4.45 ? 0.12 + 0.3 * m_exp(-m_pow((y + j - 50) / 5, 2)) : (d > 4.64 && d < 4.68 || d > 4.79 && d < 4.83 ? lo : 0.1) + 0.5 * m_exp(-m_pow((y + j * 0.8 - 47) / 6.5, 2)) * (d > 4.84 && d < 5 ? 0.25 : 1); if (d > 5) a = d > 5.4 && d < 5.7 ? 0.34 : 0.1; blend(o, c, m_min(0.84, a) * Q7); } }
/* the pool is a mirror: what stands above its far edge hangs in it upside down, broken by the wind */
function L_MIRROR(S, M, u, rough, c) { var x, y, t, r, o, p, w, T = S.T, W_ = M.wat, sh; for (x = 14; x < 104; x++) { sh = shore(x, S.lv); if (sh > 63) continue; t = m_round(sh); for (y = m_max(t, 50); y < 64; y++) { if (B[pI(x, y)] !== W_) continue; w = y - t; r = m_round(t - 1 - w * 2.3 - rough * 1.5 * SINT[m_floor(y * 60 + T * 90) & 255]); if (r < 12) r = 12; p = x + m_round((0.4 + rough * 1.6) * SINT[m_floor(y * 47 + T * 70) & 255]); p = p < 0 ? 0 : p > 127 ? 127 : p; o = (y * W + x) * 3; p = (r * W + p) * 3; fb[o] += (fb[p] - fb[o]) * u; fb[o + 1] += (fb[p + 1] - fb[o + 1]) * u; fb[o + 2] += (fb[p + 2] - fb[o + 2]) * u; if (w === 0 && c) blend(o, c, 0.3); } } }
/* sun or moon laid as a broken path over the water */
function L_PATH(M, gx, c, u, T) { var x, y, w, a; for (y = 53; y < 64; y++) { w = 5 + (y - 53) * 0.9 + 3 * SINT[m_floor(y * 71 + T * 50) & 255]; for (x = m_round(gx - w); x < gx + w; x++) if (B[pI(x, y)] === M.wat && (y + m_floor(T * 1.5)) % 3) { a = 1 - m_abs(x - gx) / w; blend((y * W + x) * 3, c, u * m_min(1, a * 1.8)); } } }
function L_FAR(u, lx, ly, c, M) { var x, y, q, v; for (y = 0; y < 44; y++) for (x = 34; x < W; x++) { q = B[pI(x, y)]; if (DD[q] > 1.1) continue; v = 1 - m_sqrt((x - lx) * (x - lx) + (y - ly) * (y - ly) * 1.7) / 38; if (v <= 0) continue; blend((y * W + x) * 3, c, m_min(0.8, u * v * 0.28)); } }
function L_BOW(v) { var x, y, u; for (y = 8; y < 42; y++) for (x = 0; x < 66; x++) { u = m_sqrt((x - 22) * (x - 22) + (y - 52) * (y - 52)) - 32; if (u >= 0 && u < 9) pd2(x, y, 1.65, RBC[m_floor(u / 1.5)], v * 0.5 * (y < 18 ? 0.55 : 1)); } }
/* shadows on the ground: short under the midday sun, long and away from the low sun or moon */
function L_SHAD(S, len, gx, u, low) { var i, n, a, x, y, j, s, X, w; for (i = 0; i < 10; i++) { n = ORD.charAt(i); a = S.A[n]; if (a.md === 0 || a.sk > 0.6 || a.alt > 1.5 || n === 'L' && a.lev < 0.5 && a.x < 22) continue; s = a.x < gx ? -1 : 1; w = { E: 11, K: 7, G: 7, Z: 8, Y: 7, L: 8, W: 6, O: 3, C: 3, H: 10 }[n]; y = m_round(a.y) + 1; for (j = 0; j < (len > 6 ? 3 : 2); j++) for (x = -w; x <= w + len; x++) { X = m_round(a.x + (x - (j ? 1 : 0)) * (len > 6 ? s : 1) + j * s * len * 0.4); if (X < 0 || X > 127 || y + j > 63 || !GND[B[pI(X, y + j)]]) continue; var o = ((y + j) * W + X) * 3, q = 1 - u * (x > w ? 1 - (x - w) / (len + 1) : 1) * (j ? 0.7 : 1); fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } } }
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'savanna', x0: 0, x1: 128, y1: 40, top: 0, base: 21, ground: 33, size: 'wide', free: [42, 100], light: -1, from: 1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = B[i] === M.sky ? 1 : 0;
  c = [5, 4, 3, 2, 1].map(function (n) { return PCOL('tc' + n, S, w3); }); STORMF.draw(f, fb, 128, 64, w3, [PCOL('sky', S, w3)], c, SKYMASK); }
function LIGHTS(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, x, y, u, a, c, q, o, wn = w3[2], w1 = w3[1], wd = w3[0], off = W3.strip, d, g = PCOL('moon', S, w3); EDGE = EDGE_;
  if (!CAP) { CAP = new Uint8Array(256); WTR = new Uint8Array(256); GND = new Uint8Array(256); SKYM = new Uint8Array(256); for (q in M) { if (!mats[q]) continue; CAP[M[q]] = /^(rk|tr|lf|ac|acl|sla|bk)$/.test(q) ? 1 : 0; } 'gr,ge,gp,mud'.split(',').forEach(function (q) { GND[M[q]] = 1; }); 'pl,pl2,pb,pb2'.split(',').forEach(function (q) { GND[M[q]] = 2; }); 'tc1,tc2,tc3,tc4,tc5'.split(',').forEach(function (q) { SKYM[M[q]] = 2; }); }
  u = smooth01(G[3], 0.3, 1); if (u > 0.01) L_CAP(C(PCOL('ice', S, w3)), u); u = G[10] * 0.4; if (u > 0.01) L_CAP(C(PCOL('ice', S, w3)), u);
  /* stars and the milky way */
  pins(k, S, M.sky, 64, 12, 36, '#f0f4ff'); u = Q[0] * smooth01(wn, 0.6, 1);
  if (u > 0.02) { if (!MW) { MW = new Float32Array(W * 40); for (y = 0; y < 40; y++) for (x = 0; x < W; x++) { d = (x - 26 - y * 0.9) / 9; MW[y * W + x] = m_exp(-d * d) * (0.3 + 0.8 * wfbm(x * 0.13, y * 0.15)); } } c = [176, 196, 255]; for (y = 0; y < 40; y++) for (x = 0; x < 90; x++) if (B[pI(x, y)] === M.sky) blend((y * W + x) * 3, c, 0.5 * u * MW[y * W + x]); }
  FRONT(S, M, w3, T, dt);
  if (Q[6] > 0.02) L_SUN(S, Q[6] * (0.34 * wd + 0.2 * w1 + 0.32 * wn));
  u = Q[5] * 0.75 + P[4] * 0.3 + 0.1 * Q[6]; if (u > 0.02) L_GUST(S, u, C(PCOL('wa2', S, w3)).map(function (v, i) { return m_min(255, (v + g[i]) / 2 + 20); }));
  /* lit edges and shadows */
  u = Q[0] + Q[6] * 0.9 + Q[5] + Q[3] * 0.8 + Q[9] * 0.7; q = Q[1] * 0.5 + Q[4] * 0.8 + Q[7] * 0.2 + Q[2] * 0.35 + Q[8] * 0.25 + Q[10] * 0.25; a = (u + q) * (w1 * 0.8 + wn * 0.5) + (Q[4] * 0.6 + Q[11] * 0.45) * wd + Q[11] * (w1 * 0.6 + wn * 0.5); if (a > 0.02) L_LIT(84, g, m_min(0.85, a));
  L_SHAD(S, 2 + m_round(20 * u * w1 + 5 * u * wn), 84, (0.16 + 0.12 * u) * (1 - 0.5 * Q[7]), 0);
  u = 0.6 - 0.22 * P[2] - 0.4 * P[8] - 0.24 * P[4] - 0.12 * Q[5] - 0.2 * Q[7]; q = 0.15 + 0.5 * Q[5] + 0.7 * P[4] + 0.5 * P[8] + 0.3 * P[2] + 0.25 * P[9]; L_MIRROR(S, M, u, m_min(0.6, q), null);
  a = (Q[0] + Q[6] * 0.8 + Q[5] * 0.7 + Q[3] * 0.7 + Q[7] * 0.3) * (w1 * 0.75 + wn * 0.7); if (a > 0.02) L_PATH(M, 82, g, a, T);
  if (Q[7] > 0.02) L_FOG(C(PCOL('mi1', S, w3)), Q[7], T, (0.42 + 0.26 * m_sin(T * 0.35)) * (1 - 0.35 * wn));
  /* everything that faces the lightning answers */
  if (!off && S.sfr.on) { q = S.sfr.flash * Q[11]; if (q > 0.01) { L_FAR(q, S.sfr.fx, S.sfr.fy, wn > 0.5 ? [255, 240, 255] : [255, 252, 220], M); L_LIT(84, [255, 250, 230], q * 0.9); } }
  /* rainbow opposite the sun, by day after rain */
  if (WET[WXN[S.wi]]) { if (P[S.wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (wd > 0.8 && (S.wi === 0 || S.wi === 6) && S.rbt < 0) S.rbt = 0; }
  if (S.rbt >= 0) { S.rbt += dt; q = !(S.wi === 0 || S.wi === 6) || wd < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); }
}
/* drops, dust and mud thrown up by the animals */
function SPARK(S, x, y, n, vx, vy, sx, sy, c) { for (var i = 0; i < n && S.sp2.length < 90; i++) S.sp2.push({ x: x + rR(-1, 1), y: y + rR(-1, 1), vx: vx + rR(-sx, sx), vy: vy + rR(-sy, sy), t: E7, c: c }); }
function DOINGS(k, S, M) {
  var dt = k.dt, i, a, q, n, x, T = S.T, wh = PCOL('wl', S, k.w3), mu = PCOL('mud', S, k.w3), sn = PCOL('slt', S, k.w3), gl_ = PCOL('ge', S, k.w3); S.em += dt * 60; q = m_floor(S.em); S.em -= q;
  for (i = 0; i < 10; i++) { n = ORD.charAt(i); a = S.A[n]; if (!a.act) { a.pa = ''; continue; }
    if (a.act === 'spray') SPARK(S, a.tip[0], a.tip[1], m_min(3, q * 2), 34 * a.dir, -16, 7, 6, 0);
    if (a.act === 'spout') SPARK(S, a.tip[0], a.tip[1], q ? 2 : 0, 12 * a.dir, -26, 8, 6, 0);
    if (a.act === 'toss' && rU() < 0.45) SPARK(S, a.tip[0], a.tip[1], q, -9 * a.dir, -14, 8, 7, 1);
    if (a.act !== a.pa) { if (a.act === 'plop') { SPARK(S, a.x - 5, a.y, 7, -14, -26, 8, 12, S.wi === 10 ? 1 : 0); SPARK(S, a.x + 5, a.y, 7, 14, -26, 8, 12, S.wi === 10 ? 1 : 0); } if (a.act === 'mud') SPARK(S, a.x - 6 * a.dir, a.y - 1, 6, -6, -24, 14, 10, 2); if (a.act === 'flick') SPARK(S, a.tip[0], a.tip[1], 3, 26 * a.dir, -18, 8, 6, 1); if (a.act === 'dip') S.rg.push([a.x + 8 * a.dir, a.y, 0]); }
    if (a.act === 'shake' && q && rU() < 0.5) SPARK(S, a.mz[0], a.mz[1], 1, 0, -10, 26, 10, S.wi === 3 ? 1 : 0);
    if (a.act === 'dust' && q && rU() < 0.6) SPARK(S, a.x + rR(-7, 7), a.y, 1, 0, -14, 12, 7, 3);
    if (a.act === 'sip' && T - (a.rt || 0) > 1.5) { a.rt = T; S.rg.push([n === 'E' ? a.tip[0] : a.mz[0], m_max(a.mz[1] + 1, shore(a.mz[0], S.lv) + 1), 0]); }
    a.pa = a.act; }
  var CO = [wh, sn, mu, gl_]; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += (q.c === 3 ? 26 : 78) * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.5 || q.y > 60 || q.vy > 0 && q.y > 56) { S.sp2.splice(i, 1); continue; } a = CO[q.c]; x = q.c === 3 ? 0.5 * (1 - q.t / 1.5) : 0.95; pd2(q.x, q.y, 99, a, x); pd2(q.x, q.y - 1, 99, a, x * 0.7); if (i % 2) pd2(q.x + 1, q.y, 99, a, x * 0.7); }
  for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 1.6) { S.rg.splice(i, 1); continue; } a = 0.45 * (1 - q[2] / 1.6); x = 1 + q[2] * 5; for (n = 0; n < 14; n++) pm(q[0] + m_cos(n * TAU / 14) * x, q[1] + m_sin(n * TAU / 14) * x * 0.34, M.wat, wh, a); }
  /* breath in the cold */
  a = G_BR(S); if (a > 0.05) for (i = 0; i < 10; i++) { n = ORD.charAt(i); q = S.A[n]; if (q.md === 0 || q.sk > 9 || n === 'C' || n === 'O') continue; x = (T * 0.42 + q.ph * 0.37) % 1; if (x > 0.6) continue; for (var j = 0; j < 4; j++) pd2(q.mz[0] + q.dir * (1.5 + x * 7 + (j & 1)) + k.wf * x * 8, q.mz[1] - x * 4 + (j >> 1) * (j === 3 ? 1 : 1), 99, '#ffffff', a * 0.62 * (1 - x / 0.6)); }
}
function G_BR(S) { return S.P[3] + S.P[10] + 0.7 * S.P[9] + 0.5 * S.P[7]; }
/* rain, flakes, hail; the hollow under the slab stays dry */
function dry(x, y) { return x < 19 && y > 39 && y < 51; }
function FALL(k, S, M) {
  var P = S.P, G = S.G, dt = k.dt, i, j, r, x, y, a, dk = 1 - k.w3[0], sl = P[4] * 0.95 + P[10] * 0.3 + P[2] * 0.12, am = P[2] * 0.42 + P[8] * 1 + P[4] * 0.8 + P[10] * 0.3, hi = C(dk > 0.5 ? '#c0dcf4' : '#ffffff'), sh = C(dk > 0.5 ? '#141c3c' : '#4c6090'), len = m_round(3 + 4 * P[8] + 2 * P[4]), q, off = W3.strip;
  if (off) return;
  /* far curtains of rain on the plain */
  a = P[2] * 0.5 + P[8] * 0.2 + P[4] * 0.6; if (a > 0.03) { q = PCOL('ov', S, k.w3); for (x = 0; x < W; x++) { j = torn(x * 0.33 + S.T * 0.5) * 0.32 + 0.5 * m_sin(x * 0.06 + S.T * 0.12) - 0.1; if (j < 0.04) continue; for (y = 20; y < 44; y++) pd2(x + (44 - y) * -sl * 0.5, y, 1.7, q, a * m_min(0.65, j)); } }
  for (i = 0; i < 72; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (60 + 38 * P[8] + 26 * P[4]) * r.s; r.x += dt * sl * 72; if (r.y > 65) { if (r.on && r.d) { x = r.x; y = rR(54, 62); if (B[pI(clamp(m_round(x), 0, 127), m_round(y))] === M.wat) S.rg.length < 4 && S.rg.push([x, y, 0.4]); else if (S.sp2.length < 70 && rU() < 0.5) SPARK(S, x, y - 1, 2, 0, -13, 9, 4, 0); } r.y = -6 - rU() * 10; r.x = rR(-34 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; q = r.d ? 99 : 4.4;
    for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (dry(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, q, sh, 0.16); pd2(x, y, q, hi, (r.d ? 0.72 : 0.42) * (j > len - 3 ? 0.55 : 1)); } }
  am = P[3] + P[10] * 0.3; if (am > 0.01 || S.fkn) { S.fkn = 0; for (i = 0; i < 52; i++) { r = S.fk2[i]; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.8); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > 65) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; S.fkn++; x = r.x + m_sin(S.T * 0.8 + r.ph) * 2.2; if (dry(x, r.y)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 4.4, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d4e0f8', 0.9); } } }
  /* hail: hits a back, bounces off, rolls out on the ground */
  for (i = 0; i < 24; i++) { r = S.hs[i]; if (!r.on) { if (P[9] < 0.02) continue; r.w -= dt; if (r.w < 0) { r.w = rR(0.1, 0.7); if (rU() < P[9]) { r.on = true; r.y = rR(-24, -3); r.x = rR(4, 126); r.b = 0; r.v = 80; r.vx = rR(-2, 6); r.g = rR(52, 62); if (r.x < 20) r.g = 37; for (j = 0; j < 10; j++) { q = S.A[ORD.charAt(j)]; if (q.md === 3 && q.sk < 1 && m_abs(q.x - r.x) < HALF[ORD.charAt(j)] * 0.45) r.g = q.y - { E: 20, K: 11, O: 9, Z: 11, Y: 10, G: 20, W: 7, L: 8, C: 9, H: 12 }[ORD.charAt(j)]; } } } continue; } r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt;
    if (r.y >= r.g && r.v > 0) { if (r.b > 1) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -24; r.vx = rR(-15, 17); r.y = r.g; if (r.g < 50) { r.vx = (rU() < 0.5 ? -1 : 1) * rR(12, 22); r.g = rR(54, 60); r.b = 1; r.v = -34; } } x = r.x; y = r.y; if (dry(x, y)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, '#ffffff', 1); pd2(x + 1, y, 99, '#ffffff', 1); pd2(x, y + 1, 99, '#eef6ff', 1); pd2(x + 1, y + 1, 99, '#b4c4e8', 1); }
  if (G[9] > 0.01) { a = PCOL('p1c', S, k.w3); q = PCOL('p1d', S, k.w3); for (i = 0; i < 120; i++) { r = S.hp[i]; if (r[2] > G[9]) continue; j = B[pI(r[0], r[1])]; if (!GND[j]) continue; pd2(r[0], r[1], 4.45, a, 1); if (i % 2) pd2(r[0] + 1, r[1], 4.45, q, 1); } }
  /* slush in the hollows of the ground, snow heaps by the rock */
  if (G[10] > 0.05) { a = PCOL('ice', S, k.w3); for (i = 0; i < 7; i++) { x = [6, 112, 98, 121, 92, 104, 2][i]; y = [54, 60, 57, 56, 51, 62, 58][i]; q = [4, 5, 4, 4, 4, 5, 3][i] * G[10]; for (j = -m_round(q); j <= q; j++) { r = m_round(1.2 * (1 - j * j / (q * q + 1)) + 0.5 * torn(x + j * 0.8)); for (var h = 0; h <= r; h++) if (x + j >= 0 && x + j < W && GND[B[pI(m_round(x + j), y + h)]]) pd2(x + j, y + h, 4.45, a, h === r && r ? 0.55 : 0.9); } } }
  /* water pours off the slab */
  a = P[8] * 0.95 + P[2] * 0.25 + P[4] * 0.4 + P[10] * 0.2; if (a > 0.05) for (i = 0; i < 5; i++) { x = [20, 22, 21, 23, 24][i]; if (i > a * 5.5) break; for (y = 40 + (i ? i : 0); y < 51; y++) { q = ((y * 1.1 - S.T * 26 - i * 5) % 9 + 9) % 9; if (q < 2 + a * 3) pd2(x + (y > 47 ? 1 : 0), y, 99, hi, 0.8); } if (i < 3 && rU() < dt * 5 * a) SPARK(S, x + 1, 51, 2, 0, -14, 9, 4, 0); }
}
world({
  id: 'savanna', noBank: true, ownWx: true, ud: 5, name: 'Savanna', how: 'A waterhole below a snow-topped mountain: an elephant showers her calf, a giraffe picks at the acacia, zebras graze and roll, a lion keeps to his rock, a warthog backs into its burrow from the hail and a hippo comes ashore at night; the pool dries, floods, freezes at the rim, and the mothers shelter their young when the weather turns',
  mats: mats, pal: pal, gl: gl, sh: [0.8, 1, 0.8], rc: '#fff2d8',
  build: function (M) { LAND(M); },
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, n, a, pl, r, x, ps; S.H = h; S.sh = w + 12 * h; ['rn', 'hs', 'fk2', 'sp2', 'rg', 'Ld', 'Gd', 'P', 'G', 'hp'].forEach(function (q) { S[q] = []; });
    S.lv = LEV[w][h] + E7; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1) + E7; S.mi = 20 + E7; S.wet = false; S.rbt = -1; S.rbv = E7; S.fe = (w === 5 && !h ? 1 : 0) + E7; S.fx = 50 + E7; S.em = E7; S.ox = 1; S.tw = E7; S.fkn = 1; S.bg = 1e9; S.fz = E7; S.sa2 = E7; S.lm = E7;
    for (i = 0; i < 12; i++) { r = i === w ? 1 : 0; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.A = {}; for (i = 0; i < 10; i++) { n = ORD.charAt(i); pl = PL[S.sh][n]; if (n === 'H' && !pl) pl = [66, 'sub', 1]; if (n === 'L' && !pl) pl = LDEF; a = S.A[n] = { x: E7, y: LANE[n] + E7, md: 0, pl: null, want: null, wt: E7, dir: 1, fs: 1 + E7, hs: 1 + E7, ds: E7, g: E7, tn: E7, mv: 0, go: 1, t: E7, ph: i * 1.37 + 0.3, lev: 0, bk: E7, sk: E7, hsk: 9 + E7, alt: E7, out: 0, hold: 0, act: '', pa: '', tip: [0.5, 0.5], mz: [0.5, 0.5], gust: false, pd: n === 'H' && !PL[S.sh][n] ? pl : null, rt: E7, j: {} };
      POSE(n, pl ? pl[1] : 'walk', a, 0, S); JN.forEach(function (q) { a.j[q] = G_[q] + E7; }); a.act = ''; if (!pl) continue; a.pl = a.want = pl; a.md = 3; x = pl[0]; a.dir = a.go = pl[2]; a.fs = a.hs = a.dir + E7; if (n === 'L') { a.lev = x === 'top' ? 1 : 0; a.x = (x === 'top' || x === 'den' ? 7 : x.length ? x[0] + 10 : x) + E7; a.y = LY(a.x, a.lev); } else { a.x = (x.length ? (x[0] + x[1]) / 2 : x) + E7; a.y = (pl[3] || (n === 'H' ? 58 : LANE[n])) + E7; } if (pl[1] === 'hole') a.bk = 11; ps = pl[1]; if (n === 'H') a.hsk = (ps === 'sub' ? 22 : ps === 'yawn' ? 4.4 : ps === 'float' ? 8.4 : E7); }
    for (i = 0; i < 72; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 52; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 64), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 24; i++) S.hs.push({ x: E7, y: E7, v: 80 + E7, b: 0, on: false, g: 56 + E7, vx: E7, w: rR(0, 1) });
    r = rng(41); for (i = 0; i < 120; i++) S.hp.push([m_floor(r() * 126), 50 + m_floor(r() * 13), r()]);
  },
  dyn: function (k, S, M) { SCENE(k, S, M); },
  post: function (k, S, M) { LIGHTS(k, S, M); DOINGS(k, S, M); FALL(k, S, M); },
  ev: [{ id: 'flock', mean: 420, dur: 16, night: true, ok: function (q) { return !q.rain && !q.snow && (!q.o.page || /clear|partly|cloudy/.test(q.o.page)); }, draw: function (e, q) { var i, a = env(e.p, 0.08, 0.92), col = q.day ? '#7c5c9c' : q.dusk ? '#5c2444' : '#c8d8ff'; for (i = 0; i < 5; i++) { var s = i % 2 ? 1 : -1, r = m_ceil(i / 2); bird(m_round(134 - e.p * 150 + r * 7), m_round(24 + s * r * 2.6 + m_sin(e.p * 7) * 2), m_sin(e.tt * 5 + i) > 0, col, a, 0.95); } } },
    { id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 14; i++) pd(98 - p * 40 + i, 20 + p * 14 - i * 0.44, 0.1, '#ffffff', a * (1 - i / 14)); } }]
});
