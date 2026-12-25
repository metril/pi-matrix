// The comparison plan: every hour x sky at three start times, weather changes while running, every rare event.
export const SK={clear:['clear',7],partly:['clear',7],windy:['clear',28],cloudy:['cloudy',7],fog:['cloudy',3],rain:['rain',7],downpour:['rain',12],hail:['rain',14],sleet:['snow',12],snow:['snow',7],lightning:['storm',14],storm:['storm',30]};
export const HR=['day','dusk','night']; const W=Object.keys(SK);
// frame: [t, dt, hour, sky, event]
export function plan(quick,events=[]){ const S=[]; let sd=7; const add=fr=>S.push({seed:sd++,fr});
  for(const t0 of quick?[0]:[0,17.3,401.7])for(const h of HR)for(const w of W){ const fr=[]; for(let i=0;i<(quick?16:50);i++)fr.push([t0+i*.1,.1,h,w,'']); add(fr); }
  const o=[...W,'clear','storm','snow','lightning','fog','downpour','hail','windy','sleet','partly','rain','cloudy'];
  for(const h of quick?['day',null]:[...HR,null]){ const fr=[]; let t=3; o.forEach((w,k)=>{ for(let i=0;i<(quick?12:40);i++){ fr.push([t,.1,h||HR[(k/3|0)%3],w,'']); t+=.1; } }); add(fr); }
  for(const e of events)for(const [h,w] of [['night','clear'],['day','partly'],...(quick?[]:[['dusk','cloudy'],['night','snow'],['day','windy'],['dusk','clear']])]){ const n=quick?30:60, dt=Math.max(.05,e.dur*1.15/n), fr=[]; let t=2; for(let i=0;i<n;i++){ fr.push([t,dt,h,w,e.id]); t+=dt; } add(fr); }
  return S; }
