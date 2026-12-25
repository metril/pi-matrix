// Split a local variable that is reused for unrelated values into one variable per live range (def-use webs).
import {isFn,walk} from './bundle.mjs';
export function splitVars(A){ let made=0; const hard=new Set();
  // functions passed straight to a call run in place; other nested functions pin the variables they capture
  const inl=new Set(); for(const f of A.fns)walk(f.body,n=>{ if(n.type==='CallExpression')for(const a of n.arguments)if(a.type==='FunctionExpression'&&n.callee.type==='MemberExpression'&&/^(forEach|map|filter|some|every|sort|reduce)$/.test(n.callee.property.name))inl.add(a); });
  for(const g of A.fns)if(!g._mod&&!inl.has(g))walk(g.body,n=>{ if(n.type==='Identifier'&&n._v&&n._v.fn&&n._v.fn!==g){ let h=n._v.fn,q=g,only=true; for(;q&&q!==h;q=q._parent)if(!inl.has(q))only=false; if(!only)hard.add(n._v); } }); 
  // A nested function that borrows an outer scratch variable, always writing it before reading, gets its own copy -
  // unless someone could read what it left behind.
  const nameOf=new Map(); for(const v of A.vars)if(v.fnNode&&!v.wr)nameOf.set(v.fnNode,v);
  for(const f of A.fns){ if(f._mod||f._args)continue; const cand=new Map(); const nest=A.fns.filter(g=>{ for(let q=g._parent;q;q=q._parent)if(q===f)return true; return false; }).filter(g=>!inl.has(g)); if(!nest.length)continue;
    const direct=new Map();
    for(const g of nest)walk(g.body,n=>{ if(isFn(n)&&n!==g&&!inl.has(n))return false; if(n.type==='Identifier'&&n._v&&n._v.fn===f&&hard.has(n._v)&&!n._v.fnNode){ if(!cand.has(n._v))cand.set(n._v,new Set()); cand.get(n._v).add(g); (direct.get(g)||direct.set(g,new Set()).get(g)).add(n._v); } });
    const args=new Set(); walk(f.body,n=>{ if(n.type==='CallExpression')for(const a of [...n.arguments,n.callee])if(isFn(a))args.add(a); }); for(const [v,gs] of cand)for(const g of gs)if(!nameOf.has(g)&&!args.has(g))cand.delete(v); if(!cand.size)continue;
    const clob=new Map(nest.map(g=>[g,new Set(direct.get(g)||[])])); for(let ch=true;ch;){ ch=false; for(const g of nest)walk(g.body,n=>{ if(isFn(n)&&n!==g&&!inl.has(n)){ if(args.has(n)&&clob.has(n))for(const v of clob.get(n))if(!clob.get(g).has(v)){ clob.get(g).add(v); ch=true; } return false; } if(n.type==='Identifier'&&n._v?.fnNode&&clob.has(n._v.fnNode))for(const v of clob.get(n._v.fnNode))if(!clob.get(g).has(v)){ clob.get(g).add(v); ch=true; } }); }
    // the same function handed over as a value could run at any time
    const val=new Set(); walk(f.body,n=>{ if(n.type==='CallExpression'&&n.callee.type==='Identifier'){ n.callee._called=true; } else if(n.type==='Identifier'&&n._v?.fnNode&&clob.has(n._v.fnNode)&&!n._called&&!(n===n._v.fnNode.id))val.add(n._v.fnNode); }); for(const g of val)for(const v of clob.get(g))cand.delete(v);
    const bad=new Set(); run(f,{vars:new Set(cand.keys()),clob,bad}); for(const g of nest)if(direct.has(g))run(g,{vars:new Set([...direct.get(g)].filter(v=>cand.has(v))),clob,bad,strict:true});
    for(const [v,gs] of cand)if(!bad.has(v)){ for(const g of gs){ const w={...v,id:A.vars.length,name:v.name,fn:g,param:false,kind:'var',writes:0,captured:false,wr:null}; A.vars.push(w); g._vars.push(w); walk(g.body,n=>{ if(isFn(n)&&n!==g&&!inl.has(n))return false; if(n.type==='Identifier'&&n._v===v)n._v=w; }); made++; } hard.delete(v); } }
  for(const f of A.fns)if(!f._mod&&!f._args)run(f);
  function run(f,X){
  const ok=X?v=>X.vars.has(v):v=>v&&!v.mod&&v.fn===f&&!(v.captured&&hard.has(v))&&!v.fnNode; const clobD=new Set(),cd=new Map(); const uf=new Map(); const F=x=>{while(uf.get(x)!==x)x=uf.get(x);return x}; const mk=(v,n)=>{const d={v,nodes:n?[n]:[]};uf.set(d,d);return d}; const U=(a,b)=>{a=F(a);b=F(b);if(a!==b)uf.set(a,b)};
  const dn=new Map(); const defs=[]; const entry=new Map(); const ent=v=>{let d=entry.get(v);if(!d){entry.set(v,d=mk(v));d.entry=true;defs.push(d)}return d}; const uses=new Map();
  const get=(s,v)=>s.get(v)||new Set([ent(v)]);
  const cp=s=>s&&new Map(s); const join=(a,b)=>{ if(!a)return b;if(!b)return a; const r=new Map(a); for(const [v,x] of b){const y=get(a,v); let same=true; for(const d of x)if(!y.has(d)){same=false;break} r.set(v,same?y:new Set([...x,...y]));} for(const [v,y] of a)if(!b.has(v)){const e=ent(v); if(!y.has(e))r.set(v,new Set([...y,e]))} return r; };
  const eq=(a,b)=>{ if(!a||!b)return a===b; for(const [v,x] of a){const y=get(b,v);if(x.size!==y.size)return false} for(const [v,x] of b){const y=get(a,v);if(x.size!==y.size)return false} return true; };
  let s=new Map(); const brk=[],cnt=[];
  const use=n=>{ if(!s||!ok(n._v))return; const D=get(s,n._v); if(X)for(const d of D)if(clobD.has(d)||X.strict&&d.entry)X.bad.add(n._v); let first=uses.get(n); for(const d of D){ if(first)U(first,d); else uses.set(n,first=d); } };
  const def=(n,join0)=>{ if(!s||!ok(n._v))return; let d=dn.get(n); if(!d){dn.set(n,d=mk(n._v,n));defs.push(d)} if(join0)for(const o of get(s,n._v))U(o,d); s.set(n._v,new Set([d])); };
  function clos(g){ let head=cp(s); for(let k=0;k<6;k++){ s=cp(head); rets.push(null); g.body.body.forEach(x=>st(x)); s=join(s,rets.pop()); const nh=join(cp(head),s); const d=eq(nh,head); head=nh; if(d)break; } s=head; }
  function leaves(n,vs,X){ for(const v of vs)if(X.vars.has(v)){ let m=cd.get(n); if(!m)cd.set(n,m=new Map()); let d=m.get(v); if(!d){ m.set(v,d=mk(v)); defs.push(d); clobD.add(d); } s.set(v,new Set([d])); } }
  const rets=[];
  function ex(n){ if(!n)return; if(isFn(n)){ if(inl.has(n)&&s)clos(n); return; } switch(n.type){ case 'Identifier': use(n);return; case 'MemberExpression': ex(n.object); if(n.computed)ex(n.property); return; case 'Property': ex(n.value);return;
    case 'AssignmentExpression': if(n.left.type==='Identifier'){ if(n.operator!=='=')use(n.left); ex(n.right); def(n.left,n.operator!=='='); } else {ex(n.left);ex(n.right)} return;
    case 'UpdateExpression': ex(n.argument); if(n.argument.type==='Identifier')def(n.argument,true); return;
    case 'ConditionalExpression': { const [t_,a]=cond(n.test); s=t_; ex(n.consequent); const b=s; s=a; ex(n.alternate); s=join(b,s); return; }
    case 'LogicalExpression': { ex(n.left); const a=cp(s); ex(n.right); s=join(a,s); return; }
    case 'CallExpression': case 'NewExpression': ex(n.callee); n.arguments.forEach(ex); if(X&&s)for(const a of [...n.arguments,n.callee])if(X.clob.has(a))leaves(a,X.clob.get(a),X); if(X&&s&&n.callee.type==='Identifier'&&X.clob.has(n.callee._v?.fnNode))leaves(n,X.clob.get(n.callee._v.fnNode),X); return; case 'ArrayExpression': n.elements.forEach(ex);return; case 'ObjectExpression': n.properties.forEach(ex);return; case 'SequenceExpression': n.expressions.forEach(ex);return; case 'BinaryExpression': ex(n.left);ex(n.right);return; case 'UnaryExpression': ex(n.argument);return; case 'Literal': case 'ThisExpression': return; default: throw Error('split '+n.type); } }
  // after a test: what is known when it held and when it did not
  function cond(n){ if(!s){ ex(n); return [null,null]; } if(n.type==='LogicalExpression'){ const [t,f_]=cond(n.left); if(n.operator==='&&'){ s=t; const [t2,f2]=cond(n.right); return [t2,join(cp(f_),f2)]; } if(n.operator==='||'){ s=f_; const [t2,f2]=cond(n.right); return [join(cp(t),t2),f2]; } } if(n.type==='UnaryExpression'&&n.operator==='!'){ const [t,f_]=cond(n.argument); return [f_,t]; } ex(n); return [s,cp(s)]; }
  function loop(test,body,update,lab,post){ let head=cp(s); for(let k=0;k<12;k++){ s=cp(head); brk.push({lab,s:null});cnt.push({lab,s:null}); let out=null; if(!post){ if(test){ const [t,f_]=cond(test); s=t; out=test.value!==true?f_:null; } } st(body); s=join(s,cnt.pop().s); if(post){ex(test);out=cp(s)} if(update)ex(update); const b=brk.pop().s; const nh=join(cp(head),s); const done=eq(nh,head); head=nh; if(done||k===11){ s=join(out,b); return; } } }
  function st(n,lab){ if(!n||!s)return; switch(n.type){ case 'VariableDeclaration': for(const d of n.declarations)if(d.init){ if(isFn(d.init)&&d.id._v?.fnNode)continue; ex(d.init);def(d.id)} return; case 'ExpressionStatement': ex(n.expression);return; case 'ReturnStatement': ex(n.argument); if(rets.length)rets.push(join(rets.pop(),s)); s=null; return; case 'ThrowStatement': ex(n.argument); s=null; return;
    case 'IfStatement': { const [t_,a]=cond(n.test); s=t_; st(n.consequent); const b=s; s=a; st(n.alternate); s=join(b,s); return; }
    case 'BlockStatement': n.body.forEach(x=>st(x));return; case 'ForStatement': if(n.init)n.init.type==='VariableDeclaration'?st(n.init):ex(n.init); loop(n.test,n.body,n.update,lab);return; case 'WhileStatement': loop(n.test,n.body,null,lab);return; case 'DoWhileStatement': loop(n.test,n.body,null,lab,true);return;
    case 'ForInStatement': { ex(n.right); const id=n.left.type==='VariableDeclaration'?n.left.declarations[0].id:n.left; const a=cp(s); loop(null,{type:'_seq',id,b:n.body},null,lab); s=join(s,a); return; } case '_seq': def(n.id); st(n.b); return;
    case 'BreakStatement': { const t=n.label?brk.findLast(b=>b.lab===n.label.name):brk.at(-1); t.s=join(t.s,s); s=null; return; } case 'ContinueStatement': { const t=n.label?cnt.findLast(b=>b.lab===n.label.name):cnt.findLast(b=>!b.sw); t.s=join(t.s,s); s=null; return; }
    case 'LabeledStatement': st(n.body,n.label.name);return; case 'SwitchStatement': { ex(n.discriminant); const h=cp(s); let fall=null,all=cp(s); brk.push({s:null}); for(const c of n.cases){ s=cp(h); if(c.test)ex(c.test); s=join(s,fall); c.consequent.forEach(x=>st(x)); fall=s; } s=join(join(all,fall),brk.pop().s); return; }
    case 'FunctionDeclaration': case 'EmptyStatement': return; case 'TryStatement': st(n.block);if(n.handler)st(n.handler.body);st(n.finalizer);return; default: throw Error('split st '+n.type); } }
  f.params.forEach(p=>{if(ok(p._v))ent(p._v)}); f.body.body.forEach(x=>st(x));
  if(X)return;
  // nodes in unreachable code keep the first variable
  const byV=new Map(); for(const d of defs){ const r=F(d); if(!byV.has(d.v))byV.set(d.v,new Set()); byV.get(d.v).add(r); }
  const vOf=new Map(); for(const [v,rs] of byV){ const e=entry.get(v); const er=v.param&&e?F(e):null; let k=0; for(const r of rs){ if(rs.size===1||(er?r===er:k===0)){vOf.set(r,v)} else { const w={...v,id:A.vars.length,name:v.name+'_'+(k+1),param:false,kind:'var',writes:0}; A.vars.push(w); vOf.set(r,w); f._vars.push(w); made++; } k++; } v.writes=v.param?0:0; }
  for(const [n,d] of dn){ n._v=vOf.get(F(d)); n._v.writes++; (n._v.wr??=[]).push(f); } for(const [n,d] of uses)n._v=vOf.get(F(d)); }
  return made; }
