// Independent finite trace model: three actors, one location, unique handoffs.
// Vector clock summaries vs explicit event DAG transitive closure.
// Run: node formal/three-actor-hb-oracle.mjs
// Not a language memory-model or compiler refinement proof.
function raceAudit(){
 const alphabet=[["read",0,"x"],["write",0,"x"],["read",1,"x"],["write",1,"x"],["read",2,"x"],["write",2,"x"],["release",0,"ab"],["acquire",1,"ab"],["release",1,"bc"],["acquire",2,"bc"],["release",2,"ca"],["acquire",0,"ca"]];
 const access=e=>e[0]==="read"||e[0]==="write";
 function oracle(trace){
  const n=trace.length,hb=Array.from({length:n},()=>Array(n).fill(false)),sig=new Map();
  for(let i=0;i<n;i++){const [op,a,k]=trace[i];for(let j=0;j<i;j++)if(trace[j][1]===a)hb[j][i]=true;
   if(op==="release"){if(sig.has(k))return "invalid";sig.set(k,i)}
   if(op==="acquire"){if(!sig.has(k)||sig.get(k)===null)return "invalid";hb[sig.get(k)][i]=true;sig.set(k,null)}
  }
  for(let k=0;k<n;k++)for(let i=0;i<n;i++)for(let j=0;j<n;j++)hb[i][j] ||= hb[i][k]&&hb[k][j];
  for(let i=0;i<n;i++)for(let j=i+1;j<n;j++)if(access(trace[i])&&access(trace[j])&&trace[i][1]!==trace[j][1]&&trace[i][2]===trace[j][2]&&(trace[i][0]==="write"||trace[j][0]==="write")&&!hb[i][j])return "race";
  return "clean";
 }
 function model(trace,mutant="correct"){
  const clocks=Array.from({length:3},()=>[0,0,0]),sig=new Map(),last=new Map();let race=false;
  for(const [op,a,k] of trace){
   if(op==="acquire"){if(!sig.has(k)||sig.get(k)===null)return "invalid";const remote=sig.get(k);if(mutant!=="ignoreAcquire")clocks[a]=clocks[a].map((v,i)=>Math.max(v,remote[i]));if(mutant!=="reuseAcquire")sig.set(k,null)}
   clocks[a][a]++;
   if(op==="release"){if(sig.has(k))return "invalid";sig.set(k,clocks[a].slice())}
   if(access([op])){const write=op==="write";
    for(const prev of last.values())if(prev.a!==a&&prev.k===k&&(write||prev.write||mutant==="readReadRace")&&!prev.clock.every((v,i)=>v<=clocks[a][i])&&mutant!=="totalOrder")race=true;
    last.set(JSON.stringify([k,a,write]),{a,k,write,clock:clocks[a].slice()})
   }
  }
  return race?"race":"clean";
 }
 let checked=0,valid=0,invalid=0,races=0;const mutants={ignoreAcquire:0,reuseAcquire:0,readReadRace:0,totalOrder:0};
 for(let code=0;code<12**5;code++){let n=code,trace=[];for(let j=0;j<5;j++){trace.push(alphabet[n%12]);n=Math.floor(n/12)}
  const expected=oracle(trace);if(model(trace)!==expected)throw Error(JSON.stringify(trace));checked++;if(expected==="invalid")invalid++;else{valid++;if(expected==="race")races++}
  for(const m of Object.keys(mutants))if(model(trace,m)!==expected)mutants[m]++;
 }
 if(Object.values(mutants).some(x=>!x))throw Error("surviving mutation");
 return {checked,valid,invalid,races,mutants};
}
console.log(JSON.stringify(raceAudit()));
