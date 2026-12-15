// CPU audit: each overlay alone against the built-in race simulator, its page's main-thread work,
// the whole browser's CPU (drawing included; software drawing here, so an upper bound) and the
// engine's. The overlays' 'cpu' notes (low / moderate / high) come from this.
//
//   cargo build --release -p apex-overlays-server
//   node tools/cpu_audit.js standings,relative,inputs     (W_<kind>/H_<kind>: window size; SECS)
const {chromium}=require('playwright');const fs=require('fs');const {execSync,spawn}=require('child_process');
const KINDS=process.argv[2].split(',');const SECS=+process.env.SECS||10;const PORT=8396;
const variants=JSON.parse(process.env.VARIANTS||'{}');
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const clk=+execSync('getconf CLK_TCK').toString();
const chromeCpu=()=>{let t=0;for(const d of fs.readdirSync('/proc')){if(!/^\d+$/.test(d))continue;try{const st=fs.readFileSync(`/proc/${d}/stat`,'utf8');const comm=st.slice(st.indexOf('(')+1,st.lastIndexOf(')'));if(!/chrom|headless/i.test(comm))continue;const f=st.split(') ')[1].split(' ');t+=(+f[11]+ +f[12])/clk;}catch{}}return t;};
const cpuOf=pid=>{const f=fs.readFileSync(`/proc/${pid}/stat`,'utf8').split(') ')[1].split(' ');return (+f[11]+ +f[12])/clk;};
(async()=>{
 const dd=fs.mkdtempSync(require('path').join(require('os').tmpdir(),'apex-cpu-'));
 const srv=spawn(require('path').join(__dirname,'..','target','release','apex-overlays-server'),['--mock','--port',String(PORT),'--data-dir',dd],{stdio:'ignore'});
 await sleep(2500);
 const base=await (await fetch(`http://127.0.0.1:${PORT}/api/config`)).json();
 const b=await chromium.launch();
 // engine idle
 let c0=cpuOf(srv.pid);await sleep(SECS*1000);const idle=(cpuOf(srv.pid)-c0)/SECS*100;
 console.log(JSON.stringify({kind:'(engine idle)',engine:+idle.toFixed(1)}));
 for(const k of KINDS){
  const [kind,vname]=k.split(':');const settings=variants[k]?.settings||{};const theme=variants[k]?.theme;
  const cfg=JSON.parse(JSON.stringify(base));
  cfg.overlays=[{id:'m',kind,name:'',enabled:true,x:0,y:0,width:+(process.env['W_'+kind]||600),height:+(process.env['H_'+kind]||300),settings}];
  if(theme) cfg.theme=Object.assign({},cfg.theme||{},theme);
  if(process.env.MODE) cfg.updateRate=process.env.MODE;
  await fetch(`http://127.0.0.1:${PORT}/api/config`,{method:'PUT',headers:{'content-type':'application/json'},body:JSON.stringify(cfg)});
  const p=await b.newPage({viewport:{width:cfg.overlays[0].width,height:cfg.overlays[0].height}});
  const s=await p.context().newCDPSession(p);await s.send('Performance.enable');
  await p.goto(`http://127.0.0.1:${PORT}/o/m`);await sleep(4000);
  const m=async()=>Object.fromEntries((await s.send('Performance.getMetrics')).metrics.map(x=>[x.name,x.value]));
  const a=await m();c0=cpuOf(srv.pid);const ch0=chromeCpu();const t0=Date.now();await sleep(SECS*1000);const z=await m();const dt=(Date.now()-t0)/1000;
  const eng=(cpuOf(srv.pid)-c0)/dt*100;const all=(chromeCpu()-ch0)/dt*100;
  const d=key=>((z[key]-a[key])/dt*100);
  console.log(JSON.stringify({kind:k,page:+d('TaskDuration').toFixed(1),script:+d('ScriptDuration').toFixed(1),layout:+(d('LayoutDuration')+d('RecalcStyleDuration')).toFixed(1),engine:+eng.toFixed(1),browser:+all.toFixed(1),frames:(z.Frames??0)-(a.Frames??0)}));
  await p.close();
 }
 await b.close();srv.kill();
})();
