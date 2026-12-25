// Assemble one world, resolve scopes, run init in node, snapshot file-level state, find what draw() reaches.
import vm from 'node:vm'; import * as acorn from 'acorn'; import fs from 'node:fs';
import {MOCKUPS as M, mockupWorlds} from './paths.mjs';
const av=process.argv; process.argv=[av[0],av[1]]; export const LB=await import(M+'/lib.mjs'); 
export const WORLDS=mockupWorlds();
export const styleOf=id=>WORLDS.find(w=>w[1]===id)[0];
import {desugar} from './desugar.mjs'; import SHARED from './patches/_shared.mjs'; export let PATCHED={n:0}; const PDIR=new URL('./patches/',import.meta.url).pathname;
export function src(id,patch){ const a=process.argv; process.argv=[a[0],a[1],id,...(id==='toriishore'?['greatswell']:[])]; let s=LB.source(styleOf(id)); process.argv=a;
  // rU draws straight from the same seeded stream
  const cut=(a,b)=>{if(s.split(a).length!==2)throw Error('marker '+a);s=s.replace(a,()=>b)};
  s=s.replace(/function rU\(\) \{[\s\S]*?\n\}\n/,()=>'function rU() { return Math.__u(); }\n');
  if(styleOf(id)==='papercut'){ // the world is made by a factory call: inline the factory so its locals become file-level
    const W0=fs.readFileSync(M+'/worlds/papercut.'+id+'.js','utf8'); const m=/^( *)world\(\{/m.exec(W0); const i=s.lastIndexOf(W0); const S0=s.slice(0,i); const f=acorn.parse(fs.readFileSync(M+'/styles/papercut.js','utf8'),{ecmaVersion:2020,allowReturnOutsideFunction:true}).body.find(n=>n.type==='FunctionDeclaration'&&n.id.name==='world'); const ft=fs.readFileSync(M+'/styles/papercut.js','utf8').slice(f.start,f.end).replace(/^function world/,'function '); s=S0+W0.replace(m[0],()=>m[1]+'('+ft+')({')+s.slice(i+W0.length); }
  s=s.replace(/typeof W3 !== 'undefined' && W3\.strip|\bW3\.strip\b(?!\s*=[^=])/g,'false').replace(/W3\.skies\[o\.page\]/g,'W3SK[o.page]').replace(/W3\.skies && W3SK/g,'W3SK').replace('var W3 = {','var W3SK = null, W3 = {').replace('for (var sk in W3.skies)','W3SK = W3.skies; for (var sk in W3.skies)'); // preview-only switch
  if(patch)for(const [a,b] of SHARED)s=s.replace(new RegExp(a.source,'g'),b);
  if(patch&&fs.existsSync(PDIR+id+'.mjs')){ for(const [a,b] of PATCHES[id]){ const n=typeof a==='string'?s.split(a).length-1:(s.match(new RegExp(a.source,a.flags+'g'))||[]).length; if(n!==1)throw Error('patch '+id+' matches '+n+': '+a); s=s.replace(a,typeof b==='string'?()=>b:b); } if(s.includes('FRESH9 = function')){ if(!s.includes('\nvar TOD = '))throw Error('no place for FRESH9'); s=s.replace('\nvar TOD = ','\nvar FRESH9 = null;\nvar TOD = '); } }
  if(patch)s=desugar(s);
  const at=s.lastIndexOf('root.PM = {');
  const I_=JSON.stringify(id); const EV=evsOf(id,s,at);
  const root=`
var __c = { t: 0, dt: 0.05, st: { ev: { act: null } }, s: {} }, __draw = worlds[${I_}].draw, __skip = false, __dur = 0;
var __evd = EVD[${I_}].map(function (d) { return { id: d.id, start: d.start || null, draw: d.draw || null, end: d.end || null }; });
function __frame(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p) {
  if (op === 9) {${patch&&/\bSTORMF\.step\(/.test(s.replace(/\/\*[\s\S]*?\*\//g,''))?' STORMF.all();':''}${/FRESH9 = function/.test(s)?' FRESH9();':''} __c.st = { ev: { act: null } }; return; }
  var o = { tod: tod, wx: wx, wind: wind, haze: haze, lights: lights, future: wx, fx: null, fwind: undefined, page: page };
  __c.t = t; __c.dt = dt;${EV?`
  var a, q;
  if (op === 1) { q = evCtx(o, __c); a = { d: __evd[k], t0: t, tt: 0, p: 0, dur: tt, skip: false }; __c.st.ev.act = a; if (a.d.start) a.d.start(a, q, __c); __skip = a.skip; __dur = a.dur; if (a.skip) __c.st.ev.act = null; return; }
  if (op === 2) { a = __c.st.ev.act; if (a) { a.tt = tt; a.p = p; if (a.d.draw) { q = evCtx(o, __c); setClip(0, 0, 95, H); a.d.draw(a, q, __c); noClip(); } } return; }
  if (op === 3) { a = __c.st.ev.act; if (a) { __c.st.ev.act = null; if (a.d.end) { q = evCtx(o, __c); a.d.end(a, q, __c); } } return; }
  a = __c.st.ev.act; if (a) { a.tt = tt; a.p = p; }`:''}
  WFLOOR = 1; noClip(); __draw(__c, o); noClip(); }
root.__frame = __frame; root.__fb = function () { return fb; }; root.__wfloor = function () { return WFLOOR; }; root.__evlist = EVD[${I_}];
/* only the world, as the background build does it */
root.__prime = function (t, dt, s) { WFLOOR = 1; clr(); noClip(); __c2.t = t; __c2.dt = dt; __c2.s = s; var o = wnorm(s); o.page = s.page; __c2.st.ev = { act: null }; worlds[${I_}].draw(__c2, o); noClip(); };
/* the mockup's own frame: scheduler, world, running event */
var __c2 = { t: 0, dt: 0, st: {}, s: {} };
root.__ref = function (t, dt, s) { WFLOOR = 1; clr(); noClip(); __c2.t = t; __c2.dt = dt; __c2.s = s; var o = wnorm(s); o.page = s.page; worldFrame(__c2, o, ${I_}); return __c2.st.ev.act ? __c2.st.ev.act.d.id : ''; };
`;
  s=s.slice(0,at)+root+s.slice(at); const late=patch===true&&!globalThis.NOLATE&&LATE()[id]; return late?applyLate(s,late):s; }
let LT; const LATE=()=>LT??=fs.existsSync(new URL('./late.json',import.meta.url))?JSON.parse(fs.readFileSync(new URL('./late.json',import.meta.url),'utf8')):{};
// tables worked out on the first frame instead of stored, see late.mjs
export function applyLate(s,l){ l.forEach((m,k)=>{ if(s.split(m.text).length!==2)throw Error('late.json no longer fits; run node late.mjs again: '+m.name); s=s.replace(m.text,()=>`${m.by} __L${k} = function () { ${m.run} };`); });
  const a='function __frame(op'; if(s.split(a).length!==2)throw Error('no __frame'); return s.replace(a,()=>`function __late() { __lateOn = 1; ${l.map((m,k)=>`__L${k}();`).join(' ')} }\n`+a).replace(/(function __frame\(op[^\n]*\{\n)/,(m,x)=>x+'  if (!__lateOn) __late();\n').replace('root.__frame = __frame;',()=>'root.__late = __late; root.__frame = __frame;').replace(/\nvar W3SK = null, /,()=>`\nvar __lateOn = 0, ${l.map((m,k)=>`__L${k} = null`).join(', ')};\nvar W3SK = null, `); }
const EVN={}; function evsOf(id,s,at){ if(!(id in EVN)){ EVN[id]=0; EVN[id]=run(s.slice(0,at)+`root.__n = EVD[${JSON.stringify(id)}].length;`+s.slice(at)).g.__n; } return EVN[id]; }
export const isFn=n=>n&&(n.type==='FunctionExpression'||n.type==='FunctionDeclaration');
const KEYS={}; const keysOf=n=>KEYS[n.type]??=Object.keys(n).filter(k=>k!=='type'&&k!=='start'&&k!=='end'&&k[0]!=='_');
export function kids(n){ const o=[],K=keysOf(n); for(let i=0;i<K.length;i++){ const v=n[K[i]]; if(v&&typeof v==='object'){ if(Array.isArray(v)){for(const x of v)if(x&&x.type)o.push(x)} else if(v.type)o.push(v); } } return o; }
export function walk(n,f){ if(f(n)===false)return; const K=keysOf(n); for(let i=0;i<K.length;i++){ const v=n[K[i]]; if(v&&typeof v==='object'){ if(Array.isArray(v)){ for(let q=0;q<v.length;q++){ const x=v[q]; if(x&&x.type)walk(x,f); } } else if(v.type)walk(v,f); } } }
export function analyse(code){
  const ast=acorn.parse(code,{ecmaVersion:2020}); const vars=[],fns=[]; let modFns=[];
  // module functions: IIFEs that run once at module level
  const iife=e=>{ if(e&&e.type==='CallExpression'&&isFn(e.callee))return e.callee; };
  function mark(body){ for(const st of body){ if(st.type==='ExpressionStatement'){const f=iife(st.expression); if(f){f._mod=true;f._call=st.expression;mark(f.body.body)}}
    else if(st.type==='VariableDeclaration')for(const d of st.declarations){const f=iife(d.init); if(f){f._mod=true;f._call=d.init;mark(f.body.body)}} 
    else if(st.type==='ReturnStatement'){const f=iife(st.argument); if(f){f._mod=true;mark(f.body.body)}} } }
  mark(ast.body);
  const mk=(name,scope,kind)=>{ if(scope.m.has(name))return scope.m.get(name); const v={id:vars.length,name,mod:scope.mod,fn:scope.fn,kind,reads:0,writes:0}; vars.push(v); scope.m.set(name,v); return v; };
  function fnScope(f,parent){ f._id=fns.length; fns.push(f); f._parent=parent.fn; const mod=!!f._mod; const sc={m:new Map(),up:parent,mod,fn:mod?null:f}; f._scope=sc; f._vars=[];
    if(f.type==='FunctionExpression'&&f.id){const v=mk(f.id.name,sc,'fnname');v.fnNode=f;}
    f.params.forEach(p=>{const v=mk(p.name,sc,'param');p._v=v;v.param=true;});
    hoist(f.body,sc); body(f.body,sc); if(sc.m.has('arguments'))f._args=true; f._vars=[...sc.m.values()]; }
  function hoist(n,sc){ walk(n,x=>{ if(x.type==='FunctionDeclaration'){const v=mk(x.id.name,sc,'fn');v.fnNode=v.fnNode?(v.multi=true,x):x;x._declv=v;return false} if(x.type==='FunctionExpression')return false; if(x.type==='VariableDeclarator'){x.id._v=mk(x.id.name,sc,'var')} if(x.type==='CatchClause'&&x.param)mk(x.param.name,sc,'var'); }); }
  function look(name,sc){ for(let s=sc;s;s=s.up)if(s.m.has(name))return s.m.get(name); return null; }
  function body(n,sc){ if(!n)return; if(isFn(n)){fnScope(n,sc);return}
    if(n.type==='Identifier'){ n._ref=true; n._v=look(n.name,sc); if(n._v){n._v.reads++; if(n._v.fn&&n._v.fn!==sc.fn)n._v.captured=true;} return }
    if(n.type==='MemberExpression'){body(n.object,sc);if(n.computed)body(n.property,sc);return}
    if(n.type==='Property'){body(n.value,sc);return}
    if(n.type==='VariableDeclarator'){ n.id._v=look(n.id.name,sc); if(n.init){n.id._v.writes++;body(n.init,sc)} return }
    if(n.type==='LabeledStatement'){body(n.body,sc);return} if(n.type==='BreakStatement'||n.type==='ContinueStatement')return;
    if(n.type==='AssignmentExpression'&&n.left.type==='Identifier'){ body(n.left,sc); if(n.left._v){n.left._v.writes++; (n.left._v.wr??=[]).push(sc.fn)} body(n.right,sc);return}
    if(n.type==='UpdateExpression'&&n.argument.type==='Identifier'){ body(n.argument,sc); if(n.argument._v){n.argument._v.writes++; (n.argument._v.wr??=[]).push(sc.fn)} return}
    for(const k of kids(n))body(k,sc); }
  const top={m:new Map(),up:null,mod:true,fn:null}; hoist(ast,top); body(ast,top);
  return {ast,vars,fns,code};
}
export function instrument(A){ // insert getters + function registration
  const ins=[]; const put=(p,s,o=0)=>ins.push([p,s,o]);
  for(const f of A.fns){ if(f._mod){ let p=f.body.start+1; for(const st of f.body.body)if(st.directive)p=st.end; put(p,`;__R({${f._scope?[...f._scope.m.values()].filter(v=>v.name!=='arguments').map(v=>v.id+':function(){return '+v.name+'}').join(','):''}});`+[...f._scope.m.values()].filter(v=>v.kind==='fn').map(v=>`__F(${v.fnNode._id},${v.name});`).join('')); }
    else if(f.type==='FunctionExpression'){ put(f.start,`__F(${f._id},`,1); put(f.end,')',-1); } }
  ins.sort((a,b)=>a[0]-b[0]||a[2]-b[2]); let o='',l=0; for(const [p,s] of ins){o+=A.code.slice(l,p)+s;l=p} return o+A.code.slice(l); }
export function mkRandom(){ const r={s:7,n:0}; const f=()=>{ r.n++; r.s=(r.s+0x6D2B79F5)|0; let t=r.s; t=Math.imul(t^(t>>>15),t|1); t^=t+Math.imul(t^(t>>>7),t|61); return ((t^(t>>>14))>>>0)/4294967296 }; f.r=r; return f; }
const SCR=new Map(); function compiled(c){ let s=SCR.get(c); if(!s){ if(SCR.size>3)SCR.clear(); SCR.set(c,s=new vm.Script(c,{filename:'w.js'})); } return s.runInThisContext(); }
// sin, pow ... from the crate's own libm: then a port that is right is the same to the last bit. NATIVE_MATH=1 uses node's.
const WM=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(new URL('./libm.wasm',import.meta.url)))).exports;
const LIBM={}; for(const k of ['sin','cos','tan','asin','acos','atan','atan2','exp','log','cbrt'])LIBM[k]=WM['m_'+k]; LIBM.pow=(x,y)=>y===2?x*x:WM.m_pow(x,y); LIBM.hypot=(...a)=>a.length===2?WM.m_hypot(a[0],a[1]):Math.hypot(...a);
export function run(code,extra={}){ // fresh realm-less instance in this context (fast globals)
  const g={}, R=new Map(), F=new Map(); const rnd=mkRandom(), eva=mkRandom(); const M2=Object.create(null); for(const k of Object.getOwnPropertyNames(Math))M2[k]=Math[k]; if(!process.env.NATIVE_MATH)Object.assign(M2,LIBM); M2.random=rnd; M2.__u=()=>(eva()*4294967296+1)/4294967296; Object.assign(M2,extra.math||{}); g.Math=M2;
  const fn=compiled('(function(Math,crypto,window,globalThis,__R,__F,console){'+code.replace('})(typeof window !== \'undefined\' ? window : this);','})(window);')+'\n})');
  fn(M2,{getRandomValues(a){for(let i=0;i<a.length;i++)a[i]=eva()*4294967296;return a}},g,{Math:M2},o=>{for(const k in o)R.set(+k,o[k])},(id,f)=>{F.set(f,id);return f},console);
  return {g,R,F,rnd,eva,Math:M2}; }
export function load(id){ const code=src(id,true),A=analyse(code); const I=run(instrument(A)); A.initDraws=I.rnd.r.n; A.val=v=>I.R.get(v.id)?.(); A.fnId=f=>I.F.get(f); A.I=I; A.id=id;
  A.Math=I.Math; reach(A); return A; }
export function reach(A){ const rf=new Set(),rv=new Set(),objs=new Map(),q=[]; const root=A.vars.find(v=>v.name==='__frame'); A.root=root.fnNode;
  const addFn=f=>{if(!rf.has(f)){rf.add(f);q.push(f)}}; const bad=[];
  const addVal=(x,path)=>{ if(x===null||typeof x!=='object'&&typeof x!=='function')return; if(typeof x==='function'){const i=A.fnId(x); if(i===undefined){bad.push('native fn '+path);return} addFn(A.fns[i]);return} if(x===A.Math||objs.has(x))return; objs.set(x,path); if(ArrayBuffer.isView(x))return; for(const k of Object.keys(x))addVal(x[k],path+'.'+k); };
  const addVar=v=>{ if(!v||rv.has(v))return; if(v.fnNode&&!v.wr){rv.add(v);if(!v.fnNode._mod)addFn(v.fnNode);return} if(!v.mod)return; rv.add(v); addVal(A.val(v),v.name); };
  addFn(A.root); while(q.length){ const f=q.pop(); walk(f.body,n=>{ if(isFn(n)&&n!==f){addFn(n);} if(n.type==='Identifier'&&n._v)addVar(n._v); if(n.type==='Identifier'&&n._ref&&!n._v&&n.name!=='undefined')(A.globals??=new Set()).add(n.name); }); }
  // functions living inside other functions are translated within them
  A.rf=rf; A.rv=rv; A.objs=objs; A.bad=bad; A.escaped=[...rf].filter(f=>f._parent&&![...rf].includes(f._parent)); return A; }
export const PATCHES={}; if(fs.existsSync(PDIR))for(const f of fs.readdirSync(PDIR))PATCHES[f.slice(0,-4)]=(await import(PDIR+f)).default;
process.argv=av;
