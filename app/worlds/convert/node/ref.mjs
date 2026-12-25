// node ref.mjs <world> [quick] [patched] [warm]   frames of the JS mockup on stdout for `<world> check`
import {src,run} from './bundle.mjs'; import {plan,SK,HR} from './scen.mjs'; import fs from 'node:fs';
export function* frames(id,quick,patched,warm){ const code=src(id,patched); let P=plan(quick,run(code).g.__evlist);
  for(const s of P){ const I=run(code); I.eva.r.s=s.seed; I.eva.r.n=0; I.rnd.r.s=s.seed+1000; I.rnd.r.n=0; yield {seed:s.seed,n:s.fr.length};
    if(warm){ const q=[I.eva.r.s,I.rnd.r.s]; I.eva.r.s=I.rnd.r.s=7; const [t,dt,h,w]=s.fr[0]; I.g.__prime(t,dt,{tod:h,wx:SK[w][0],wind:SK[w][1],page:w}); [I.eva.r.s,I.rnd.r.s]=q; I.eva.r.n=I.rnd.r.n=0; }
    for(const [t,dt,h,w,e] of s.fr){ const act=I.g.__ref(t,dt,{tod:h,wx:SK[w][0],wind:SK[w][1],page:w,forceEvent:e||undefined}); yield {t,dt,h,w,e,act,fb:I.g.__fb(),wind:SK[w][1],wf:I.g.__wfloor(),nev:I.eva.r.n,namb:I.rnd.r.n}; } } }
// Which events the mockup's `ok` tests allow: every hour x scene, winds around the thresholds, both playlists.
export function okTable(id){ const code=src(id,false).replace('root.__evlist = ',()=>`root.__evok = function (s, np) { var o = wnorm(s); o.page = s.page; var q = evCtx(o, __c2); return EVD[${JSON.stringify(id)}].filter(function (d) { return evOk(d, q, np); }).map(function (d) { return d.id; }).join(','); };\nroot.__evlist = `); const I=run(code), T=[];
  for(const h of HR)for(const w in SK)for(const wind of new Set([SK[w][1],0,15.9,16,21.9,22,40]))for(const np of [false,true])T.push({h,w,wind,np,ids:I.g.__evok({tod:h,wx:SK[w][0],wind,page:w},np)});
  return T; }
if(import.meta.filename===process.argv[1]){ const [id,...o]=process.argv.slice(2); const strz=s=>{const b=Buffer.from(s);return Buffer.concat([Buffer.from([b.length]),b])}; let q=[],n=0;
  const out=()=>{ let b=Buffer.concat(q); q=[];n=0; while(b.length){ try{ b=b.subarray(fs.writeSync(1,b)); }catch(e){ if(e.code!=='EAGAIN')throw e; } } };
  { const T=okTable(id), head=Buffer.from(Uint32Array.of(0xffffffff,T.length).buffer); q.push(head); for(const c of T)q.push(strz(c.h),strz(c.w),Buffer.from(Float64Array.of(c.wind).buffer),strz(c.np?'np':''),strz(c.ids)); }
  for(const f of frames(id,o.includes('quick'),o.includes('patched'),o.includes('warm'))){ if(f.fb)q.push(Buffer.from(Float64Array.from([f.t,f.dt,f.wind,f.wf,f.nev,f.namb]).buffer),strz(f.h),strz(f.w),strz(f.e),strz(f.act),Buffer.from(f.fb)); else q.push(Buffer.from(Uint32Array.from([f.seed,f.n]).buffer)); if(++n>40)out(); } out(); }
