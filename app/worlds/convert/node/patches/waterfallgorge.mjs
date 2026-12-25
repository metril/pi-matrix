const own = m => m.replace(/\bb\b/g, 'bk').replace('bk = CO', 'var bk = CO');
export default [[/b = COL\[n\]; h = 4;.*?\n/, own], [/b = COF\[n\]; h = 4;.*?\n/, own]];
