// Whole-program type inference by unification over the draw-reachable code and the init snapshot.
import {load,walk,isFn,kids} from './bundle.mjs'; import {splitVars} from './split.mjs';
export const TA=new Set(['Float32Array','Float64Array','Uint8Array','Int8Array','Int16Array','Uint16Array','Int32Array','Uint32Array','Uint8ClampedArray']);
const HEX=/^#[0-9a-fA-F]{6}$/; export const isHex=s=>typeof s==='string'&&HEX.test(s);
export const hexRgb=s=>{const v=parseInt(s.slice(1),16);return [v>>16&255,v>>8&255,v&255]};
let TN=0;
export const T=(k,o)=>({id:TN++,k,p:null,...o}); export const find=t=>{while(t.p)t=t.p;return t};
export const num=()=>T('n',{n:true}), bool=()=>T('n',{b:true}), nn=()=>T('n'), str=()=>T('s'), tv=()=>T('v'), arr=(el,o)=>T('a',{el,c:new Map(),lens:new Set(),...o}), rec=()=>T('r',{f:new Map()}), und=()=>T('v',{u:true}), nul=()=>T('v',{z:true});
export function infer(A,opt={}){
  const poly=new Set(opt.poly||[]), conf=[], warn=[], insts=[], byFn=new Map(); let cur=null,curI=null,depth=0;
  const loc=n=>n?A.code.slice(n.start,Math.min(n.end,n.start+90)).replace(/\s+/g,' '):'';
  const later=[]; // deferred until a type is known
  const known=t=>{t=find(t);return t.k!=='v'};
  function on(t,cb){ t=find(t); if(t.k!=='v')cb(t); else (t.q??=[]).push(cb); }
  let sink=null;
  function clash(a,b,why){ if(sink){sink.push([a.k,b.k,why]);return} conf.push({a:a.k,b:b.k,why,at:loc(cur),fn:curI?.fn.id?.name||A.vars.find(v=>v.fnNode===curI?.fn)?.name,I:curI}); }
  function unify(a,b,why=''){ a=find(a);b=find(b); if(a===b)return a; 
    if(a.k==='v'||b.k==='v'){ if(a.k!=='v')[a,b]=[b,a]; /* a is var */ a.p=b; if(a.u)b.u=true; if(a.z)b.z=true; const q=a.q; a.q=null; if(q){ if(b.k==='v')b.q=(b.q||[]).concat(q); else for(const f of q)f(find(b)); } return find(b); }
    if(a.k!==b.k&&(a.k==='n'&&a.lit&&!a.b&&/^[ar]$/.test(b.k)||b.k==='n'&&b.lit&&!b.b&&/^[ar]$/.test(a.k))){ if(a.k!=='n')[a,b]=[b,a]; a.p=b; b.z=true; return b; }
    /* '' where the others are lists or colours stands for none */ if(a.k==='s'&&b.k==='a'&&a.e||b.k==='s'&&a.k==='a'&&b.e){ if(a.k==='a')[a,b]=[b,a]; a.p=b; b.z=true; return b; }
    if(a.k!==b.k){ // tuples are records with numeric names
      if(a.k==='a'&&b.k==='r')[a,b]=[b,a];
      if(a.k==='r'&&b.k==='a'&&a.tuple&&!b.dynel&&!b.ta){ const c=b.c; b.p=a; if(b.u)a.u=1; if(b.z)a.z=1; for(const l of b.lens)a.lens.add(l); for(const [i,t] of c)unify(field(a,String(i)),t,why); return a; }
      if(a.k==='a'&&b.k==='s')[a,b]=[b,a]; if(a.k==='s'&&b.k==='a'&&b.hx&&!/^arg /.test(why)){ b.p=a; if(b.u)a.u=1; if(b.z)a.z=1; return a; } // a colour name among other words: keep all of them as text
      if(a.k==='r'&&b.k==='a'&&a.f.size===0&&!a.dyn){ a.p=b; if(a.u)b.u=1; return b; }
      clash(a,b,why); return a; }
    if(a.u)b.u=true; if(a.z)b.z=true;
    if(a.k==='n'){ a.p=b; b.lit=!!(a.lit&&b.lit); if(a.n)b.n=true; if(a.b)b.b=true; return b; }
    if(a.k==='s'){ a.p=b; b.e=a.e&&b.e; return b; }
    if(a.k==='a'){ /* a list known only from being indexed takes the kind of the other */ if(a.guess!==b.guess){ if(a.guess&&!a.ta)a.ta=b.ta; if(b.guess&&!b.ta)b.ta=a.ta; } b.guess=a.guess&&b.guess; const ka=a.ta==='Float64Array'?null:a.ta, kb=b.ta==='Float64Array'?null:b.ta; const soft=!process.env.NOSOFT&&(!ka||!kb)&&!/^arg /.test(why); if(soft&&ka!==kb){ warn.push('typed array held as plain'); b.soft=true; } if(!soft&&ka!==kb&&(ka||kb)&&(ka||0)!==(kb||0)){ clash({k:'a:'+(a.ta||'Array')},{k:'a:'+(b.ta||'Array')},why); return a; }
      a.p=b; b.ta=b.ta&&a.ta?b.ta:null; b.mut||=a.mut; b.unk||=a.unk; b.idn||=a.idn; b.hx=!!(a.hx&&b.hx); for(const l of a.lens)b.lens.add(l); const dyn=a.dynel||b.dynel; const c=a.c;
      unify(a.el,b.el,why); for(const [i,t] of c){ if(b.c.has(i))unify(b.c.get(i),t,why); else b.c.set(i,t); } if(dyn)collapse(b); return find(b); }
    if(a.k==='r'){ a.p=b; if(a.tuple)b.tuple=true; if(a.lens){b.lens??=new Set();for(const l of a.lens)b.lens.add(l)} if(a.dyn){ if(b.dyn)unify(a.dyn,b.dyn,why); else b.dyn=a.dyn; } b.nk||=a.nk; b.dynw||=a.dynw; b.forin||=a.forin; for(const [n,t] of a.f){ const r=find(b); if(r.f.has(n))unify(r.f.get(n),t,why+'.'+n); else r.f.set(n,t); } return find(b); }
    if(a.k==='fn'){ a.p=b; b.rng||=a.rng; for(const i of a.ids)b.ids.add(i); while(b.ps.length<a.ps.length)b.ps.push(tv()); a.ps.forEach((t,i)=>unify(t,b.ps[i],why)); unify(a.r,b.r,why); b.val||=a.val; return b; }
    throw Error(a.k); }
  function collapse(a){ a=find(a); if(a.k!=='a')return; a.dynel=true; for(;;){ a=find(a); if(a.k!=='a')return; if(!a.c.size)break; const [i,t]=a.c.entries().next().value; a.c.delete(i); unify(t,a.el,'array element '+i); } }
  function field(r,name){ r=find(r); let t=r.f.get(name); if(!t)r.f.set(name,t=tv()); return t; }
  function shallow(t){ t=find(t); return t.k==='a'?'a'+(t.ta||'')+(t.el?shallow(t.el):''):t.k; }
  function elem(a,i){ a=find(a); if(a.k!=='a')return tv(); if(a.dynel||a.ta||i===undefined||i>40){ collapse(a); return find(a).el||tv(); } let t=a.c.get(i); if(!t)a.c.set(i,t=tv()); return t; }
  // --- values from the snapshot
  const vals=new Map();
  function valT(x){ if(x===undefined)return und(); if(x===null)return nul(); if(typeof x==='number'){ const t=num(); if(x===0&&!NOLIT)t.lit=true; return t; } if(typeof x==='boolean')return bool(); if(typeof x==='string'){ if(isHex(x))return hexT(); const t=str(); if(x==='')t.e=true; return t; }
    if(vals.has(x))return vals.get(x); if(typeof x==='function'){ const i=A.fnId(x); if(i===undefined){ const m=Object.getOwnPropertyNames(A.Math).find(k=>A.Math[k]===x); return T('fn',{ps:[num(),num()],r:num(),ids:new Set(['Math.'+m])}); } A.fns[i]._asval=true; return fnT(A.fns[i]); }
    if(ArrayBuffer.isView(x)){ const t=arr(num(),{ta:x.constructor.name,dynel:true}); t.lens.add(x.length); vals.set(x,t); return t; }
    if(Array.isArray(x)){ const t=arr(tv()); vals.set(x,t); t.lens.add(x.length); const kinds=new Set(); if(x.length>40)t.dynel=true; const gap=x.length>1&&x.some(isHex)&&x.every(y=>isHex(y)||y===0||y===''); for(let i=0;i<x.length;i++)unify(elem(t,i),gap&&!isHex(x[i])?nul():valT(x[i]),'data'); if(Object.keys(x).length>x.length)warn.push('array with extra props'); return find(t); }
    const t=rec(); vals.set(x,t); { const ks=Object.keys(x); if(ks.length&&(ks.every(isHex)||ks.every(k=>/^(0|-?[1-9]\d*)$/.test(k)))){ t.nk=true; t.dyn=tv(); for(const k of ks)unify(t.dyn,valT(x[k]),'data.'+k); return find(t); } } for(const k of Object.keys(x))unify(field(t,k),valT(x[k]),'data.'+k); return find(t); }
  const hexT=()=>{const t=arr(num(),{dynel:true,hx:true});t.lens.add(3);return t};
  // --- functions
  function inst(fn,forceNew){ let I=byFn.get(fn); if(I&&!forceNew)return I; I={fn,vt:new Map(),et:new Map(),rt:new Map(),id:insts.length}; if(!forceNew)byFn.set(fn,I); insts.push(I); return I; }
  function bodyOf(I){ if(I.done)return; I.done=true; const sv=[cur,curI]; curI=I; stmts(I.fn.body.body,I,I.fn); [cur,curI]=sv; }
  const vt=(v,I)=>{ if(v.mod){ if(!v.ty){ v.ty=tv(); unify(v.ty,valT(A.val(v)),'init '+v.name); } return v.ty; } let t=I.vt.get(v); if(!t)I.vt.set(v,t=tv()); return t; };
  const rt=(f,I)=>{let t=I.rt.get(f);if(!t)I.rt.set(f,t=tv());return t};
  const top=f=>{while(f._parent)f=f._parent;return f};
  function fnT(f,I){ const J=I&&f._parent?I:inst(f); if(f._ft&&!f._parent)return f._ft; const t=T('fn',{ps:f.params.map(p=>vt(p._v,J)),r:rt(f,J),ids:new Set([f._id]),val:true}); if(!f._parent){f._ft=t; bodyOf(J);} return t; }
  const stack=[],copies=[];
  function callFn(f,args,I,n){ if(f.id?.name==='rng'&&!f._parent&&/seed \+ 0x6D2B79F5/.test(A.code.slice(f.start,f.end))){ n._rng=true; need(args[0],'seed'); return T('fn',{ps:[],r:num(),ids:new Set(['rng']),rng:true}); } let J; if(f._parent)J=I; else if(poly.has(f)){ const s=stack.find(s=>s.fn===f); J=s||inst(f,true); (I.sub??=new Map()).set(n,J); } else J=inst(f);
    f.params.forEach((p,i)=>{ const pt=vt(p._v,J); if(i<args.length){ const c0=conf.length; const at=args[i]; sink=null; unify(at,pt,`arg ${i} of ${f.id?.name||f._nm}`); if(conf.length>c0)for(const c of conf.slice(c0)){c.callee=f} } else { find(pt).u=true; p._v.opt=true; } });
    if(!f._parent&&!J.done){ stack.push(J); if(stack.length>60)throw Error('poly recursion'); bodyOf(J); stack.pop(); } if(f._parent&&!f._walked?.has(I)){ (f._walked??=new Set()).add(I); stmts(f.body.body,I,f);} return rt(f,J); }
  function inlineFn(f,ps,I){ f.params.forEach((p,i)=>{ if(ps[i])unify(vt(p._v,I),ps[i],'callback arg'); }); f._inline=true; stmts(f.body.body,I,f); return rt(f,I); }
  function cb(n,ps,I){ if(n.type==='Identifier'&&!n._v&&n.name==='Boolean')return bool(); if(isFn(n)){ I.et.set(n,T('fn',{ps,r:rt(n,I),ids:new Set([n._id])})); return inlineFn(n,ps,I); } if(n.type==='Identifier'&&n._v?.fnNode&&!n._v.wr){ const f=n._v.fnNode; return callFn(f,ps.slice(0,f.params.length),I,n); } const t=ex(n,I),r=tv(); unify(t,T('fn',{ps,r,ids:new Set()}),'callback'); return r; }
  // --- statements
  const exits=s=>s&&(/^(Return|Continue|Break)Statement$/.test(s.type)||s.type==='BlockStatement'&&exits(s.body.at(-1)));
  function stmts(b,I,F){ for(const s of b){ if(s.type!=='FunctionDeclaration')st(s,I,F); if(s.type==='ReturnStatement'||s.type==='IfStatement'&&exits(s.consequent)&&fold(s.test,I)===true)break; } for(const s of b)if(s.type==='FunctionDeclaration')st(s,I,F); }
  function st(s,I,F){ if(!s)return; const sv=cur; cur=s; switch(s.type){
    case 'FunctionDeclaration': if(!s._walked?.has(I)){(s._walked??=new Set()).add(I); s.params.forEach(p=>vt(p._v,I)); stmts(s.body.body,I,s);} break;
    case 'VariableDeclaration': for(const d of s.declarations)if(d.init){ cur=d; if(d.init.type==='FunctionExpression'&&d.id._v.fnNode===d.init){ const f=d.init; if(!f._walked?.has(I)){(f._walked??=new Set()).add(I); f.params.forEach(p=>vt(p._v,I)); stmts(f.body.body,I,f);} } else unify(vt(d.id._v,I),ex(d.init,I),'='+d.id.name); } break;
    case 'ExpressionStatement': exv(s.expression,I); break;
    case 'ReturnStatement': if(s.argument)unify(rt(F,I),ex(s.argument,I),'return'); break;
    case 'IfStatement': { const k=fold(s.test,I); cond(s.test,I); if(k!==false)st(s.consequent,I,F); if(k!==true)st(s.alternate,I,F); break; }
    case 'ForStatement': if(s.init)s.init.type==='VariableDeclaration'?st(s.init,I,F):exv(s.init,I); if(s.test)cond(s.test,I); if(s.update)exv(s.update,I); st(s.body,I,F); break;
    case 'WhileStatement': case 'DoWhileStatement': cond(s.test,I); st(s.body,I,F); break;
    case 'ForInStatement': { const v=s.left.type==='VariableDeclaration'?s.left.declarations[0].id:s.left; const o=ex(s.right,I); on(o,t=>{ if(t.k==='a'){unify(vt(v._v,I),num(),'for in array');return} unify(vt(v._v,I),t.nk?num():str(),'for in'); if(t.k==='r')t.forin=true;else clash(t,{k:'r'},'for in')}); st(s.body,I,F); break; }
    case 'BlockStatement': stmts(s.body,I,F); break; case 'LabeledStatement': st(s.body,I,F); break;
    case 'SwitchStatement': { const d=ex(s.discriminant,I); for(const c of s.cases){ if(c.test)unify(d,ex(c.test,I),'case'); stmts(c.consequent,I,F); } break; }
    case 'BreakStatement': case 'ContinueStatement': case 'EmptyStatement': break;
    default: warn.push('stmt '+s.type); } cur=sv; }
  // typeof tests whose answer is already known
  function fold(n,I){ const r=fold0(n,I); if(r===undefined&&opt.memo){ const m=opt.memo.get(n.start+':'+n.end); if(m!==undefined)return m; } return r; }
  function fold0(n,I){ if(n.type==='UnaryExpression'&&n.operator==='!'){const k=fold(n.argument,I);return k===undefined?k:!k} if(n.type!=='BinaryExpression'||!/^[!=]==?$/.test(n.operator)||n.left.type!=='UnaryExpression'||n.left.operator!=='typeof')return; const a=n.left.argument; let k; if(a.type==='Identifier'&&!a._v)k='undefined'; else { const t=find(ex(a,I)); if(t.k==='v')return; if(t.u&&(t.k!=='a'))return; k={n:t.b&&!t.n?'boolean':'number',s:'string',a:'object',r:'object',fn:'function'}[t.k]; } const r=k===n.right.value; return n.operator[0]==='!'?!r:r; }
  // --- expressions
  function ex(n,I){ const sv=cur; if(n.type!=='Literal'&&n.type!=='Identifier')cur=n; let t=ex1(n,I); cur=sv; I.et.set(n,t); return t; }
  // value not used: branches need not agree
  function exv(n,I){ if(n.type==='ConditionalExpression'){ const k=fold(n.test,I); cond(n.test,I); if(k!==false)exv(n.consequent,I); if(k!==true)exv(n.alternate,I); } else if(n.type==='LogicalExpression'){ cond(n.left,I); exv(n.right,I); } else if(n.type==='SequenceExpression')n.expressions.forEach(e=>exv(e,I)); else { ex(n,I); return; } I.et.set(n,tv()); }
  const cond=(n,I)=>{ if(n.type==='LogicalExpression'){ cond(n.left,I);cond(n.right,I); const t=bool(); I.et.set(n,t); return t; } if(n.type==='UnaryExpression'&&n.operator==='!'){cond(n.argument,I); const t=bool(); I.et.set(n,t); return t;} return ex(n,I); };
  const need=(t,why)=>unify(t,nn(),why);
  function ex1(n,I){ switch(n.type){
    case 'Literal': { if(n.regex)return T('re'); const t=valT(n.value); if(n.value===0&&!NOLIT)t.lit=true; return t; }
    case 'Identifier': if(!n._v){ if(n.name==='undefined')return und(); if(n.name==='NaN'||n.name==='Infinity')return num(); if(n.name==='Math')return T('math'); warn.push('global '+n.name); return tv(); } if(n._v.fnNode&&!n._v.wr){ const f=n._v.fnNode; f._asval=true; return fnT(f,I); } return vt(n._v,I);
    case 'ArrayExpression': { const t=arr(tv()); t.lens.add(n.elements.length); if(!n.elements.length){t.lens.clear();t.unk=true;} if(n.elements.length>40)t.dynel=true; n.elements.forEach((e,i)=>unify(elem(t,i),e?ex(e,I):und(),'array literal item '+i)); return t; }
    case 'ObjectExpression': { const t=rec(); if(n.properties.length>(globalThis.FEWNUM??6)&&n.properties.every(p=>p.key.type==='Literal'&&typeof p.key.value==='number')){ t.nk=true; t.dyn=tv(); for(const p of n.properties)unify(t.dyn,ex(p.value,I),'{number: }'); return t; } for(const p of n.properties)unify(field(t,p.key.name??String(p.key.value)),ex(p.value,I),'{'+(p.key.name??p.key.value)+'}'); return t; }
    case 'FunctionExpression': { n._asval=true; if(!n._walked?.has(I)){(n._walked??=new Set()).add(I); n.params.forEach(p=>vt(p._v,I)); stmts(n.body.body,I,n);} return fnT(n,I); }
    case 'SequenceExpression': { n.expressions.slice(0,-1).forEach(e=>exv(e,I)); return ex(n.expressions.at(-1),I); }
    case 'ConditionalExpression': { const k=fold(n.test,I); cond(n.test,I); if(k===true)return ex(n.consequent,I); if(k===false)return ex(n.alternate,I); const a=ex(n.consequent,I),b=ex(n.alternate,I); return unify(a,b,'?:'); }
    case 'LogicalExpression': { const a=n.operator==='&&'&&n.left.type==='LogicalExpression'&&n.left.operator==='||'?cond(n.left,I):ex(n.left,I),b=ex(n.right,I),x=find(a),y=find(b); if(n.operator==='&&'){ if(/^(a|r|fn)$/.test(x.k)&&y.k!=='v'){ if(y.k!=='n')y.u=true; return b; } if(x.k===y.k&&x.k!=='v')return unify(a,b,'&&'); if(y.k==='v'){return b} if(y.k!=='n')y.u=true; return b; } if(x.k==='n'&&y.k!=='n'&&y.k!=='v'){ warn.push('num||obj '+loc(n)); return b; } if(y.k==='n'&&x.k!=='n'&&x.k!=='v'){ I.orb??=new Set(); I.orb.add(n); return bool(); } return unify(a,b,'||'); }
    case 'UnaryExpression': { if(n.operator==='typeof'){ex(n.argument,I);return str()} if(n.operator==='!'){cond(n.argument,I);return bool()} const a=ex(n.argument,I); if(n.operator==='delete')return bool(); if(n.operator==='void')return und(); if(n.operator==='+'&&find(a).k==='s')return num(); need(a,'unary'); return num(); }
    case 'UpdateExpression': need(ex(n.argument,I),'++'); unify(ex(n.argument,I),num(),'++'); return num();
    case 'BinaryExpression': { const a=ex(n.left,I),b=ex(n.right,I),o=n.operator; if(o==='+')return plus(a,b); if(o==='in'){on(b,t=>{if(t.k==='r')t.forin=true});return bool()} if(/^[!=]==?$/.test(o)){ const x=find(a),y=find(b); if(x.k==='v'||y.k==='v'){ if((x.k==='v'&&(x.u||x.z)&&n.left.type!=='MemberExpression')||(y.k==='v'&&(y.u||y.z)&&n.right.type!=='MemberExpression')){ if(x.k!=='v'){x.un=1} } else if(x.k==='n'||y.k==='n'){ need(a,'cmp');need(b,'cmp'); } else unify(a,b,'==='); } else if(x.k===y.k&&x.k!=='n'&&x.k!=='s'){x.idn=true;unify(a,b,'===')} return bool(); } if(find(a).k==='s'||find(b).k==='s')return bool(); need(a,o);need(b,o); return /[<>]=?$/.test(o)&&!/<<|>>/.test(o)?bool():num(); }
    case 'AssignmentExpression': { const l=n.left; let lt; if(n._skip){ const f=n.right; if(!f._walked?.has(I)){(f._walked??=new Set()).add(I); f.params.forEach(p=>vt(p._v,I)); stmts(f.body.body,I,f);} return tv(); } if(l.type==='MemberExpression'&&l.property.name==='length'&&!l.computed){ on(ex(l.object,I),t=>{t.mut=true;t.unk=true}); const r=ex(n.right,I); return r; }
      if(l.type==='MemberExpression'){ lt=member(l,I,true); I.et.set(l,lt); } else lt=vt(l._v,I),I.et.set(l,lt);
      const r=ex(n.right,I); if(n.operator==='='){ unify(lt,r,'='); return lt; } if(n.operator==='+='){ const p=plus(lt,r); unify(lt,p,'+='); return lt; } need(lt,n.operator);need(r,n.operator);unify(lt,num(),n.operator);return lt; }
    case 'MemberExpression': return member(n,I,false);
    case 'NewExpression': { const c=n.callee.name, as=n.arguments.map(a=>ex(a,I)); if(TA.has(c)){ const t=arr(num(),{ta:c,dynel:true}); const L=n.arguments[0]; if(L?.type==='Literal')t.lens.add(L.value); else t.unk=true; if(as[0]){const a=find(as[0]); if(a.k==='v')later.push(()=>{ if(find(as[0]).k==='v')need(as[0],'new size'); });} return t; } if(c==='Array'){ return arr(tv(),{unk:true,dynel:true}); } warn.push('new '+c); return tv(); }
    case 'CallExpression': return call(n,I);
    default: warn.push('expr '+n.type); return tv(); } }
  function plus(a,b){ const x=find(a),y=find(b); if(x.k==='s'||y.k==='s'||x.k==='a'&&x.hx&&y.k==='n'||y.k==='a'&&y.hx&&x.k==='n')return str(); if(x.k==='n'&&y.k==='n')return num(); const r=tv(); let done=false; const f=()=>{ if(done)return; const x=find(a),y=find(b); if(x.k==='s'||y.k==='s'||x.k==='a'&&x.hx&&y.k==='n'||y.k==='a'&&y.hx&&x.k==='n'){done=true;unify(r,str())} else if(x.k==='n'&&y.k==='n'){done=true;unify(r,num())} else if(x.k!=='v'&&y.k!=='v'){done=true;clash(x,y,'+')} }; on(a,f);on(b,f); later.push(()=>{ if(!done){ need(a,'+');need(b,'+'); f(); } }); return r; }
  function member(n,I,w){ const o=ex(n.object,I), O=find(o); if(O.k==='math')return n.property.name in {PI:1,E:1,SQRT2:1,LN2:1,SQRT1_2:1}?num():T('fn',{ps:[num(),num()],r:num(),ids:new Set(['Math.'+n.property.name])});
    if(!n.computed){ const p=n.property.name; if(p==='length')return num(); if(O.k==='a'||O.k==='s'||O.k==='n'){ clash(O,{k:'r'},'.'+p); return tv(); } if(O.k==='v')unify(o,rec(),'.'+p); return find(o).k==='r'?field(o,p):tv(); }
    if(n.property.type==='Literal'&&typeof n.property.value==='string'){ if(O.k==='v')unify(o,rec()); return field(o,n.property.value); }
    const it=ex(n.property,I); const c=n.property.type==='Literal'?n.property.value:undefined; const r=tv(); const cN=cur;
    const Gc=curI; const at=g=>(...x)=>{ const sv=[cur,curI]; cur=cN;curI=Gc; try{ return g(...x); }finally{ [cur,curI]=sv; } }; on(it,at(K=>{ if(K.k==='s'){ if(find(o).k==='v')unify(o,rec(),'[str]'); const t=find(o); if(t.k!=='r'){clash(t,{k:'r'},'[string key]');return} if(!t.dyn){ t.dyn=tv(); const xs=[...t.f.values()].map(find).filter(x=>x.k!=='v'); if(xs.length>1&&(xs.every(x=>x.k==='a'&&!x.ta&&sig(x)===sig(xs[0]))||xs.every(x=>x.k==='s')))for(const x of xs)unify(t.dyn,x,'dyn key'); } if(w)t.dynw=true; unify(r,t.dyn,'[k]'); return; }
      if(K.k==='a'){ if(find(o).k==='v')unify(o,rec(),'[colour]'); const t=find(o); if(t.k!=='r'){clash(t,{k:'r'},'[colour key]');return} t.nk=true; if(!t.dyn)t.dyn=tv(); unify(r,t.dyn); return; }
      if(K.k!=='n'){clash(K,{k:'index'},'index');return}
      const f=at(t=>{ if(t.k==='s'){unify(r,str());return} if(t.k==='r'){ if(t.tuple&&c!==undefined){unify(r,field(t,String(c)));return} if(t.tuple){ clash(t,{k:'a'},'dynamic index into mixed tuple'); return } t.nk=true; if(!t.dyn)t.dyn=tv(); unify(r,t.dyn); return; } if(t.k!=='a'){clash(t,{k:'a'},'[num]');return} if(w&&!(n.object.type==='Identifier'&&n.object._v?.owned))t.mut=true; unify(r,elem(t,c),'[i]'); });
      if(find(o).k==='v'){ if(n.object.type!=='Identifier'||true){ on(o,f); later.push(()=>{ if(find(o).k==='v')unify(o,arr(tv(),{unk:false,guess:true})); }); } } else f(find(o)); }));
    if(find(it).k==='v')later.push(()=>{ if(find(it).k==='v')need(it,'index') });
    return r; }
  // rough shape, enough to tell a colour from a list of colours
  const sig=(t,d=0)=>{ if(!t||d>4)return '?'; t=find(t); return t.k==='a'?'a'+(t.guess&&!t.ta?'~':t.ta||'')+(t.hx?'h':'')+sig(t.dynel||!t.c.size?t.el:[...t.c.values()].find(x=>!/^[vn]$/.test(find(x).k))||[...t.c.values()][0],d+1).replace('h',''):t.k; };
  const NUMM=new Set(['charCodeAt','indexOf','lastIndexOf']);
  function call(n,I){ const c=n.callee; 
    if(isFn(c)){ const as=n.arguments.map(a=>ex(a,I)); return callFn(c,as,I,n); }
    if(c.type==='Identifier'){ if(!c._v){ const as=n.arguments.map(a=>ex(a,I)); if(c.name==='parseInt'||c.name==='parseFloat'||c.name==='Number')return num(); if(c.name==='String')return str(); if(c.name==='Boolean')return bool(); warn.push('call '+c.name); return tv(); }
      if(c._v.fnNode&&!c._v.wr){ const f=c._v.fnNode; f._nm=c.name; const as=n.arguments.map(a=>ex(a,I)); return callFn(f,as,I,n); }
      const mf=A.R_(c._v); if(mf!==undefined&&typeof mf==='function'&&!c._v.wr){ const id=A.fnId(mf), as=n.arguments.map(a=>ex(a,I)); if(id!==undefined){ (I.dir??=new Map()).set(n,A.fns[id]); return callFn(A.fns[id],as,I,n); } n._math=Object.getOwnPropertyNames(A.Math).find(k=>A.Math[k]===mf); as.forEach(a=>need(a,'math')); return num(); }
      const as=n.arguments.map(a=>ex(a,I)); const r=tv(); c._v.called=true; I.et.set(c,vt(c._v,I)); unify(vt(c._v,I),T('fn',{ps:as,r,ids:new Set()}),'call '+c.name); return r; }
    if(c.type!=='MemberExpression'){ const f=ex(c,I), as=n.arguments.map(a=>ex(a,I)), r=tv(); unify(f,T('fn',{ps:as,r,ids:new Set()}),'call expr'); return r; }
    if(c.computed){ const f=ex(c,I), as=n.arguments.map(a=>ex(a,I)), r=tv(); unify(f,T('fn',{ps:as,r,ids:new Set()}),'call []'); return r; }
    const m=c.property.name; const o=ex(c.object,I); let O=find(o); const a=n.arguments;
    if(O.k==='math'){ a.forEach(x=>need(ex(x,I),'math')); n._math=m; return num(); }
    if(c.object.type==='Identifier'&&!c.object._v){ a.forEach(x=>ex(x,I)); if(c.object.name==='String')return str(); if(c.object.name==='Object'&&m==='keys')return arr(str(),{unk:true,dynel:true}); if(c.object.name==='Array'&&m==='isArray')return bool(); if(m==='from'&&(TA.has(c.object.name)||c.object.name==='Array')&&a.length===1){ n._from=c.object.name; const s=ex(a[0],I); if(find(s).k==='v')unify(s,arr(num())); collapse(s); return c.object.name==='Array'?arr(num(),{unk:true,dynel:true}):arr(num(),{ta:c.object.name,dynel:true,unk:true}); } if(c.object.name==='Array'&&m==='from'){} warn.push('static '+c.object.name+'.'+m); return tv(); }
    if(m==='toString'&&a.length===1&&a[0].value===16){ need(o,'toString'); ex(a[0],I); return str(); }
    if(O.k==='re'){ unify(ex(a[0],I),str(),'re'); return bool(); }
    // a method that is a program function held in a constant record
    if(c.object.type==='Identifier'&&c.object._v?.mod&&!c.object._v.wr){ const rv=A.R_(c.object._v); const fv=rv&&typeof rv==='object'&&!ArrayBuffer.isView(rv)&&!Array.isArray(rv)&&Object.hasOwn(rv,m)?rv[m]:undefined; if(typeof fv==='function'&&A.fnId(fv)!==undefined){ const F=A.fns[A.fnId(fv)]; (I.dir??=new Map()).set(n,F); return callFn(F,a.map(x=>ex(x,I)),I,n); } }
    if(O.k==='r'){ const f=field(o,m), as=a.map(x=>ex(x,I)), r=tv(); unify(f,T('fn',{ps:as,r,ids:new Set()}),'call .'+m); find(f).val=true; return r; }
    const R=tv(); const go=O=>{ if(O.k==='s'){ if(NUMM.has(m)){a.forEach(x=>ex(x,I));unify(R,num());return} a.forEach(x=>ex(x,I)); if(m==='split'){unify(R,arr(str(),{unk:true,dynel:true}));return} unify(R,str()); return; }
      if(O.k==='r'){ warn.push('late method .'+m); return; }
      const A_=()=>{collapse(o);return find(o).el||tv()}; const mu=()=>{const t=find(o);t.mut=true;t.unk=true;t.lens.clear()};
      switch(m){ 
        case 'push': case 'unshift': mu(); a.forEach(x=>unify(ex(x,I),A_(),'push')); unify(R,num()); break;
        case 'pop': case 'shift': mu(); { const e=A_(); find(e).u=true; unify(R,e); } break;
        case 'fill': find(o).mut=true; a.forEach((x,i)=>i?need(ex(x,I)):unify(ex(x,I),A_(),'fill')); unify(R,o); break;
        case 'set': find(o).mut=true; { const s=ex(a[0],I); on(s,s=>{ if(s.k==='a')collapse(s)}); if(a[1])need(ex(a[1],I)); if(find(s).k==='v')unify(s,arr(num())); } break;
        case 'slice': { const O=find(o), l0=a[0]?.value, l1=a[1]?.value; if(a.length===2&&typeof l0==='number'&&typeof l1==='number'&&l1>l0&&l1<=8&&(O.k==='r'||O.k==='a'&&!O.dynel&&!O.ta&&!O.unk&&[...O.lens].every(l=>l>=l1))){ a.forEach(x=>ex(x,I)); const t=arr(tv()); t.lens.add(l1-l0); for(let i=l0;i<l1;i++)unify(elem(t,i-l0),O.k==='r'?field(o,String(i)):elem(o,i),'slice'); collapse(t); n._tslice=[l0,l1]; unify(R,t); break; } }
          a.forEach(x=>need(ex(x,I))); { collapse(o); const s=find(o); if(s.k!=='a'){ unify(R,o); break; } const t=arr(s.el,{ta:s.ta,dynel:true}); if(!a.length)copies.push([o,t]); if(a.length)t.unk=true; else for(const l of s.lens||[])t.lens.add(l); if(s.unk)t.unk=true; if(s.el&&find(s.el).k==='n')t.el=T('n',{n:find(s.el).n,b:find(s.el).b}); unify(R,t); } break;
        case 'subarray': a.forEach(x=>need(ex(x,I))); collapse(o); find(o).unk=true; find(o).sub=true; warn.push('subarray'); unify(R,o); break;
        case 'copyWithin': a.forEach(x=>need(ex(x,I))); find(o).mut=true; break;
        case 'concat': a.forEach(x=>{ const t=ex(x,I); collapse(o); const e=find(find(o).el); const X=find(t); if(X.k==='a'&&(e.k!=='a'||shallow(X)!==shallow(e)))unify(t,o,'concat'); else if(X.k==='v')unify(t,o,'concat'); else {(n._ci??=new Set()).add(x); unify(t,find(o).el,'concat item');} }); collapse(o); find(o).unk=true; unify(R,o); break;
        case 'splice': mu(); a.forEach((x,i)=>i<2?need(ex(x,I)):unify(ex(x,I),A_(),'splice')); unify(R,arr(A_(),{unk:true,dynel:true})); break;
        case 'reverse': mu(); collapse(o); unify(R,o); break;
        case 'indexOf': case 'lastIndexOf': unify(ex(a[0],I),A_()); unify(R,num()); break;
        case 'join': if(a[0])ex(a[0],I); collapse(o); unify(R,str()); break;
        case 'sort': mu(); { const e=A_(); if(a[0])need(cb(a[0],[e,e],I),'sort'); unify(R,o); } break;
        case 'forEach': cb(a[0],[A_(),num(),o],I); break;
        case 'map': { const e=A_(); const s=find(o); const r=cb(a[0],[e,num(),o],I); const t=arr(r,{dynel:true}); if(s.ta){t.ta=s.ta;t.el=num();} (find(o).cp??=[]).push(t); for(const l of s.lens||[])t.lens.add(l); if(s.unk)t.unk=true; unify(R,t); } break;
        case 'filter': { cb(a[0],[A_(),num(),o],I); unify(R,arr(A_(),{unk:true,dynel:true})); } break;
        case 'some': case 'every': cb(a[0],[A_(),num()],I); unify(R,bool()); break;
        case 'reduce': { const e=A_(); const r=a[1]?ex(a[1],I):e; const q=cb(a[0],[r,e,num()],I); unify(r,q,'reduce'); unify(R,r); } break;
        default: warn.push('method .'+m+' on '+O.k); a.forEach(x=>ex(x,I)); } };
    if(O.k==='v'){ const G=curI,N=cur; const isStr=/^(charAt|charCodeAt|split|replace|trim|toUpperCase|substr|substring)$/.test(m); if(isStr){unify(o,str(),'.'+m);go(find(o))} else { a.forEach(x=>{if(!isFn(x))ex(x,I)}); let dn=false; const g=t=>{ if(dn)return; dn=true; const sv=[cur,curI];cur=N;curI=G; go(t); [cur,curI]=sv; }; if(/^(push|forEach|map|pop|splice|sort|fill|filter|some|every|unshift|shift)$/.test(m)){unify(o,arr(tv()));g(find(o));} else {on(o,g);later.push(()=>{if(!dn){unify(o,arr(tv()));}})} } } else go(O);
    return R; }
  A.R_=v=>v.mod?A.val(v):undefined;
  // --- run
  const I=inst(A.root); A.root.params.forEach(p=>unify(vt(p._v,I),/^(tod|wx|page)$/.test(p.name)?str():p.name==='lights'?bool():num())); bodyOf(I);
  while(later.length){ const f=later.shift(); f(); }
  // copies made before the length of the source was known
  // tuples: constant-index-only arrays with mixed element types
  function finish(t,seen){ t=find(t); if(seen.has(t))return; seen.add(t);
    if(t.k==='a'){ if(!t.dynel){ const ks=new Set([...t.c.values()].map(x=>find(x)).filter(x=>x.k!=='v').map(x=>x.k==='a'?'a'+(x.ta||''):x.k)); let mixed=ks.size>1; if(!mixed&&t.c.size>1){ const cs=[...t.c.values()].map(find); if(cs.every(x=>x.k==='a')||cs.every(x=>x.k==='r')){ mixed=deepDiffer(cs); } } if(mixed){ t.k='r';t.tuple=true;t.f=new Map([...t.c].map(([i,x])=>[String(i),x])); } else collapse(t); } }
    if(t.k==='a')finish(t.el,seen); else if(t.k==='r'){ if(t.dyn)joinDyn(t); for(const x of [...find(t).f.values()])finish(x,seen); if(find(t).dyn)finish(find(t).dyn,seen); } else if(t.k==='fn'){t.ps.forEach(x=>finish(x,seen));finish(t.r,seen)} }
  function deepDiffer(cs){ const sh=(t,d=0)=>{ if(!t||d>6)return '?'; t=find(t); const h=x=>sh(x,d+1); return t.k==='a'?(t.dynel||new Set([...t.c.values()].map(h)).size<2?'a('+(t.ta||'')+h(t.dynel?t.el:([...t.c.values()][0]||t.el))+')':'t'):t.k==='r'?'r':t.k==='v'?'?':t.k}; const s=new Set(cs.map(x=>sh(x))); s.delete('?'); return s.size>1&&![...s].some(x=>x.includes('?')); }
  const uncopy=()=>{ for(let g=1;g;){ g=0; for(const [o,t] of copies){ const a=find(o),b=find(t); if(a.k==='a'&&b.k==='a'&&!a.ta!==!b.ta){ a.ta=b.ta=null; g=1; } } } };
  // a list whose places have their own types reads as a record
  const tup=(x,y)=>{ x=find(x); y=find(y); if(x.k==='a')[x,y]=[y,x]; return x.k==='r'&&x.tuple&&y.k==='a'&&!y.dynel&&y.c.size>1; };
  const wild=(a,b)=>{ const X=/^a(~|[A-Z]\w*?Array)?/; for(;;){ if(a[0]==='?'||b[0]==='?'||a==='v'||b==='v')return true; const p=X.exec(a),q=X.exec(b); if(!p||!q)return a===b; if((p[1]||'')!==(q[1]||'')&&p[1]!=='~'&&q[1]!=='~')return false; a=a.slice(p[0].length); b=b.slice(q[0].length); if(!a||!b)return true; } };
  function joinDyn(t){ const ks=[...t.f].map(([n,x])=>[n,x]); const g=x=>sig(x).replace(/Float64Array/g,'').replace('h',''); const dv=g(t.dyn); if(find(t.dyn).k==='v'||/[~?v]/.test(dv.slice(-1))&&find(t.dyn).k==='a'){ const c=new Map(); for(const [n,x] of ks)if(find(x).k!=='v'&&wild(g(x),dv))c.set(g(x),(c.get(g(x))||0)+1); const best=[...c].sort((a,b)=>/[?~]/.test(a[0])-/[?~]/.test(b[0])||b[1]-a[1])[0]; if(c.size>1)t.partdyn=true; const rp=best&&ks.find(([n,x])=>g(x)===best[0])[1]; if(best)for(const [n,x] of ks)if(g(x)===best[0]||wild(g(x),best[0])||tup(x,rp))unify(t.dyn,x,'dyn key '+n); } else for(const [n,x] of ks){ const a=g(x),b=g(t.dyn); if(a===b||find(x).k==='v'||wild(a,b)||/v$/.test(a+b)&&a[0]===b[0]||tup(x,t.dyn))unify(t.dyn,x,'dyn key '+n); else t.partdyn=true; } }
  const seen=new Set(); for(let r=0;r<3;r++){ seen.clear(); for(const v of A.rv)if(v.ty)finish(v.ty,seen); for(const J of insts){for(const t of J.vt.values())finish(t,seen);for(const t of J.et.values())finish(t,seen);for(const t of J.rt.values())finish(t,seen)} while(later.length)later.shift()(); uncopy(); }
  // `list || number` kept as a value would silently turn into a truth value
  { const vc=new Set(); for(const f of A.fns)walk(f.body,n=>{ const v=n.type==='Property'?n.value:n.type==='AssignmentExpression'?n.right:n.type==='VariableDeclarator'?n.init:null; if(v)vc.add(v); if(n.type==='CallExpression')for(const a of n.arguments)vc.add(a); }); for(const J of insts)if(J.orb)for(const n of J.orb)if(vc.has(n))conf.push({a:'obj',b:'n',why:'|| kept as a value',at:loc(n),fn:J.fn.id?.name,I:J}); }
  return {A,insts,conf,warn,vals,find,vt,root:I,fold,poly,unify};
}
export function prep(A){ // var f = function(){} written once -> named function
  for(const f of A.fns)walk(f.body,n=>{ if(isFn(n)&&n!==f)return false; if(n.type==='VariableDeclarator'&&n.init?.type==='FunctionExpression'&&n.id._v.writes===1&&!n.id._v.fnNode){ n.id._v.fnNode=n.init; n.init._nm=n.id.name; } }); 
  // Math aliases
  for(const v of A.vars)if(v.mod&&!v.wr&&A.R_0(v)===A.Math)v.isMath=true;
  for(const f of A.fns)walk(f.body,n=>{ if(n.type==='Identifier'&&n._v&&n._v.isMath){ n._v=null; n.name='Math'; } if(n.type==='VariableDeclarator'&&n.init&&n.init.type==='Identifier'&&n.init.name==='Math'&&n.id._v){ n.id._v.isMath=true; } });
  for(const f of A.fns)walk(f.body,n=>{ if(n.type==='Identifier'&&n._v&&n._v.isMath&&n!==undefined){ n._v=null; n.name='Math'; } if(n.type==='VariableDeclaration')n.declarations=n.declarations.filter(d=>!(d.init&&d.init.type==='Identifier'&&d.init.name==='Math')); });
}
// a small array literal that one function builds up and only ever returns can be a plain value
export function markOwned(A){ for(const f of A.fns){ if(f._mod)continue; const bad=new Set(),lit=new Map(); const fresh=e=>e.type==='ArrayExpression'&&e.elements.length&&e.elements.length<9||e.type==='CallExpression'&&e.callee.type==='MemberExpression'&&e.callee.property.name==='slice'&&!e.arguments.length; walk(f.body,n=>{ if(isFn(n)){ walk(n.body,m=>{if(m.type==='Identifier'&&m._v)bad.add(m._v)}); return false; }
    if(n.type==='VariableDeclarator'&&n.id._v&&n.init){ if(fresh(n.init))lit.set(n.id._v,n); else bad.add(n.id._v); }
    if(n.type==='AssignmentExpression'&&n.left.type==='Identifier'&&n.left._v){ if(n.operator==='='&&fresh(n.right))lit.set(n.left._v,n); else bad.add(n.left._v); }
    if(n.type==='AssignmentExpression'&&n.right.type==='Identifier')bad.add(n.right._v);
    for(const k in n){ if(k[0]==='_'||k==='type')continue; const v=n[k]; for(const x of Array.isArray(v)?v:[v])if(x&&x.type==='Identifier'&&x._v){ const okUse=n.type==='MemberExpression'&&k==='object'&&(n.computed||n.property.name==='length')||n.type==='ReturnStatement'||n.type==='VariableDeclarator'&&k==='id'||n.type==='AssignmentExpression'&&k==='left'; if(!okUse)bad.add(x._v); } }
    if(n.type==='CallExpression'&&n.callee.type==='MemberExpression'&&n.callee.object.type==='Identifier')bad.add(n.callee.object._v); });
  for(const v of lit.keys())if(!bad.has(v)&&!v.mod&&!v.param)v.owned=true; } }
function fnAssign(A){ for(const f of A.fns)walk(f.body,n=>{ if(isFn(n)&&n!==f)return false; if(n.type==='AssignmentExpression'&&n.operator==='='&&n.left.type==='Identifier'&&n.left._v&&!n.left._v.mod&&n.right.type==='FunctionExpression'&&n.left._v.writes===1&&!n.left._v.fnNode){ const v=n.left._v; v.fnNode=n.right; v.wr=null; n.right._nm=v.name; n._skip=true; } }); }
let NOLIT=false; export function analyseWorld(id,extra){ NOLIT=false; const a=analyse1(id,extra); if(!a.conf.length)return a; NOLIT=true; const b=analyse1(id,extra); if(b.conf.length<a.conf.length)return b; NOLIT=false; return analyse1(id,extra); }
function analyse1(id,extra){ let poly=new Set(extra||[]),r,memo; for(let k=0;k<12;k++){ const A=load(id); A.R_0=v=>A.val(v); prep(A); A.split=splitVars(A); markOwned(A); fnAssign(A); A.R_=v=>v.mod?A.val(v):undefined; const P=new Set([...poly].map(i=>A.fns[i])); r=infer(A,{poly:P,memo}); r.rounds=k; { const m=new Map(); for(const I of r.insts)for(const [n] of I.et)if(n.type==='BinaryExpression'&&n.left.type==='UnaryExpression'&&n.left.operator==='typeof'){ const v=r.fold(n,I), key=n.start+':'+n.end; m.set(key,m.has(key)&&m.get(key)!==v?undefined:v); } const same=memo&&[...m].every(([a,b])=>memo.get(a)===b); memo=m; if(!same&&k<11&&r.conf.length&&!(r.conf.some(c=>c.callee&&!c.callee._parent&&!poly.has(c.callee._id))))continue; } const add=new Set(r.conf.filter(c=>c.callee&&!c.callee._parent&&!poly.has(c.callee._id)).map(c=>c.callee._id)); if(!add.size)break; for(const i of add)poly.add(i); } return r; }
