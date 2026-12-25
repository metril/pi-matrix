// Places written as a number, as [from, to] or as a word: number stays in [0], the range moves to [5], the word to [6].
export const split = 'PL.forEach(function (p) { for (var k in p) if (Array.isArray(p[k]) && typeof p[k][0] !== "number") { var e = p[k]; if (typeof e[0] === "string") { e[5] = null; e[6] = e[0]; } else e[5] = e[0]; e[0] = NaN; } });\n';
export const same = 'function samePl(a, b) { return a[1] === b[1] && a[2] === b[2] && (a[3] || 0) === (b[3] || 0) && (a[5] ? !!b[5] && a[5][0] === b[5][0] && a[5][1] === b[5][1] : !b[5] && a[0] === b[0]); }\n';
