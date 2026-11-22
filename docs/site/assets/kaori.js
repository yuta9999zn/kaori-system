(function(){
const norm=s=>s.normalize('NFD').replace(/[̀-ͯ]/g,'').replace(/đ/g,'d').replace(/Đ/g,'D').toLowerCase();
const q=document.getElementById('q'),box=document.getElementById('results');let idx=window.KAORI_INDEX||[],sel=-1;
function show(list){box.innerHTML=list.map((e,i)=>`<a href="${e.h}"${i===sel?' class="on"':''}><b>${e.c}</b><span>${e.t}</span><small>${e.k}</small></a>`).join('');box.style.display=list.length?'block':'none'}
function run(){const v=norm(q.value.trim());sel=-1;if(v.length<2){show([]);return}
 const a=[],b=[];for(const e of idx){const c=norm(e.c),t=norm(e.t);if(c===v||c.startsWith(v))a.push(e);else if(c.includes(v)||t.includes(v))b.push(e);if(a.length>=14)break}
 show(a.concat(b).slice(0,14))}
if(q){q.addEventListener('input',run);q.addEventListener('keydown',e=>{const items=box.querySelectorAll('a');if(e.key==='ArrowDown'){sel=Math.min(sel+1,items.length-1);e.preventDefault()}
 else if(e.key==='ArrowUp'){sel=Math.max(sel-1,0);e.preventDefault()}else if(e.key==='Enter'&&items.length){location.href=items[Math.max(sel,0)].getAttribute('href');return}else if(e.key==='Escape'){show([]);return}else return;
 items.forEach((x,i)=>x.classList.toggle('on',i===sel))});
 document.addEventListener('click',e=>{if(!e.target.closest('.search'))show([])});
 document.addEventListener('keydown',e=>{if(e.key==='/'&&document.activeElement!==q){e.preventDefault();q.focus()}})}
const side=document.querySelector('.side'),menu=document.querySelector('.menu');if(menu)menu.addEventListener('click',()=>side.classList.toggle('open'));
const cur=document.querySelector('.side a.cur');if(cur){let d=cur.closest('details');while(d){d.open=true;d=d.parentElement.closest('details')}cur.scrollIntoView({block:'center'})}
const ver=document.getElementById('ver');if(ver&&window.KAORI_VERSIONS){const here=document.body.dataset.release,arch=document.body.dataset.archived==='1',page=location.pathname.split('/').pop()||'index.html';
 for(const r of window.KAORI_VERSIONS){const o=document.createElement('option');o.value=r.archived?(arch?'../'+r.version+'/':'versions/'+r.version+'/')+page:(arch?'../../':'')+page;
  o.textContent=r.archived?('Bản phát hành '+r.version+' · '+r.title):'Bản đang soạn';if((arch&&r.archived&&r.version===here)||(!arch&&!r.archived))o.selected=true;ver.appendChild(o)}
 ver.addEventListener('change',()=>{location.href=ver.value})}
const links=[...document.querySelectorAll('.toc a')];if(links.length&&'IntersectionObserver'in window){const map=new Map(links.map(a=>[a.getAttribute('href').slice(1),a]));
 const io=new IntersectionObserver(es=>{for(const e of es)if(e.isIntersecting){links.forEach(a=>a.classList.remove('on'));const a=map.get(e.target.id);if(a){a.classList.add('on');a.scrollIntoView({block:'nearest'})}}},{rootMargin:'-70px 0px -75% 0px'});
 map.forEach((a,id)=>{const el=document.getElementById(id);if(el)io.observe(el)})}
const FONT=(document.querySelector('link[href*="fonts.googleapis.com/css2"]')||{}).href||'';
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function natural(svg){const vb=svg.viewBox&&svg.viewBox.baseVal;if(vb&&vb.width)return[vb.width,vb.height];const r=svg.getBoundingClientRect();return[r.width,r.height]}
function titleOf(box){let n=box;while(n&&n.tagName!=='ARTICLE'){let p=n.previousElementSibling;while(p){if(/^H[1-6]$/.test(p.tagName))return p.textContent.replace(/#$/,'').trim();p=p.previousElementSibling}n=n.parentElement}return document.title}
function setMode(box,svg,mode){const[w,h]=natural(svg);if(mode==='real'){svg.style.maxWidth='none';svg.setAttribute('width',w);svg.setAttribute('height',h);box.classList.add('real')}
 else{svg.style.maxWidth=svg.dataset.mw||'';if(svg.dataset.w)svg.setAttribute('width',svg.dataset.w);else svg.removeAttribute('width');if(svg.dataset.h)svg.setAttribute('height',svg.dataset.h);else svg.removeAttribute('height');box.classList.remove('real')}
 box.querySelectorAll(':scope > .dtools button[data-a]').forEach(b=>b.classList.toggle('on',b.dataset.a===mode))}
function openViewer(svg,title){const[w,h]=natural(svg),c=svg.cloneNode(true);c.removeAttribute('style');c.setAttribute('width',w);c.setAttribute('height',h);
 const css='*{box-sizing:border-box}html,body{height:100%;margin:0}body{display:flex;flex-direction:column;background:#f2f0e9;color:#20241e;font:14px Manrope,"Segoe UI",Arial,sans-serif}header{display:flex;gap:8px;align-items:center;padding:10px 14px;background:#172019;color:#f5f3eb;flex-wrap:wrap}header b{font-weight:600;margin-right:auto}header small{opacity:.7;font-size:12px;margin-right:8px}button{height:32px;min-width:34px;padding:0 12px;border:1px solid #3a4a3c;background:#202b22;color:#f0efe6;border-radius:5px;font:13px inherit;cursor:pointer}button:hover{border-color:#d5e5a0}#pct{min-width:58px;text-align:center;font:12px "IBM Plex Mono",Consolas,monospace}#stage{flex:1;overflow:auto;cursor:grab;padding:24px}#stage.drag{cursor:grabbing;user-select:none}#wrap{display:inline-block;background:#fbfaf6;border:1px solid #d9d8ce;border-radius:6px;padding:16px}@media print{header{display:none}#stage{overflow:visible;padding:0}#wrap{border:0}}';
 const js='(function(){var svg=document.querySelector("#wrap svg"),stage=document.getElementById("stage"),pct=document.getElementById("pct"),W='+w+',H='+h+',z=1;function set(v){z=Math.max(0.1,Math.min(8,v));svg.setAttribute("width",W*z);svg.setAttribute("height",H*z);pct.textContent=Math.round(z*100)+" %"}function fit(){set(Math.min((stage.clientWidth-84)/W,(stage.clientHeight-84)/H))}function fitw(){set((stage.clientWidth-84)/W)}function on(id,f){document.getElementById(id).onclick=f}on("zi",function(){set(z*1.25)});on("zo",function(){set(z/1.25)});on("z1",function(){set(1)});on("zf",fit);on("zw",fitw);on("pr",function(){window.print()});on("dl",function(){var a=document.createElement("a");a.href=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(svg)],{type:"image/svg+xml"}));a.download=document.title.replace(/[^\\w\\u00C0-\\u1EF9 -]+/g,"").trim()+".svg";a.click()});stage.addEventListener("wheel",function(e){if(e.ctrlKey||e.metaKey){e.preventDefault();set(z*(e.deltaY<0?1.12:1/1.12))}},{passive:false});var d=null;stage.addEventListener("pointerdown",function(e){d={x:e.clientX,y:e.clientY,l:stage.scrollLeft,t:stage.scrollTop};stage.classList.add("drag")});window.addEventListener("pointermove",function(e){if(d){stage.scrollLeft=d.l-(e.clientX-d.x);stage.scrollTop=d.t-(e.clientY-d.y)}});window.addEventListener("pointerup",function(){d=null;stage.classList.remove("drag")});window.addEventListener("keydown",function(e){if(e.key==="+"||e.key==="=")set(z*1.25);else if(e.key==="-")set(z/1.25);else if(e.key==="0")set(1);else if(e.key==="f"||e.key==="F")fit()});var fw=(stage.clientWidth-84)/W;set(fw>=1?1:(fw>=0.6?fw:0.8))})();';
 const html='<!doctype html><html lang="vi"><head><meta charset="utf-8"><title>'+esc(title)+' — KAORI</title>'+(FONT?'<link href="'+esc(FONT)+'" rel="stylesheet">':'')+'<style>'+css+'</style></head><body><header><b>'+esc(title)+'</b><small>Ctrl + lăn chuột để phóng to · kéo để di chuyển · phím + − 0 F</small><button id="zo" title="Thu nhỏ">−</button><span id="pct">100 %</span><button id="zi" title="Phóng to">+</button><button id="zw">Vừa chiều rộng</button><button id="zf">Vừa màn hình</button><button id="z1">100 %</button><button id="dl">Tải SVG</button><button id="pr">In</button></header><div id="stage"><div id="wrap">'+c.outerHTML+'</div></div><script>'+js+'<\/script></body></html>';
 const win=window.open('','_blank');if(win){win.document.open();win.document.write(html);win.document.close()}else{location.href=URL.createObjectURL(new Blob([html],{type:'text/html;charset=utf-8'}))}}
function addTools(box){if(box.querySelector(':scope > .dtools'))return;const svg=box.querySelector('svg');if(!svg)return;
 svg.dataset.w=svg.getAttribute('width')||'';svg.dataset.h=svg.getAttribute('height')||'';svg.dataset.mw=svg.style.maxWidth||'';
 const bar=document.createElement('div');bar.className='dtools';
 bar.innerHTML='<button type="button" data-a="fit" title="Co sơ đồ vừa chiều rộng trang">Vừa khung</button><button type="button" data-a="real" title="Hiện đúng kích thước, cuộn để xem">Kích thước thật</button><button type="button" data-a="win" title="Mở sơ đồ ở cửa sổ mới để phóng to, kéo, tải về">Mở cửa sổ mới ↗</button>';
 box.insertBefore(bar,box.firstChild);
 bar.addEventListener('click',e=>{const a=e.target.dataset&&e.target.dataset.a;if(!a)return;if(a==='win')openViewer(svg,titleOf(box));else setMode(box,svg,a)});
 const[w]=natural(svg);setMode(box,svg,(box.clientWidth-30)/w<0.62?'real':'fit')}
window.KAORI_TOOLS={addTools,openViewer,natural};
window.KAORI_MERMAID={ok:0,errors:[]};
if(window.mermaid){mermaid.initialize({startOnLoad:false,securityLevel:'strict',theme:'base',fontFamily:"Manrope, 'Segoe UI', Arial, sans-serif",
 themeVariables:{primaryColor:'#fbfaf6',primaryBorderColor:'#53684b',primaryTextColor:'#20241e',lineColor:'#53684b',secondaryColor:'#eef3dc',tertiaryColor:'#f2f0e9',fontSize:'13px',
 actorBkg:'#d5e5a0',actorBorder:'#53684b',signalColor:'#20241e',signalTextColor:'#20241e',labelBoxBkgColor:'#eef3dc',labelBoxBorderColor:'#53684b',noteBkgColor:'#f3e3a6',noteBorderColor:'#b08a1e',
 clusterBkg:'#f2f0e9',clusterBorder:'#b9bbad',edgeLabelBackground:'#fbfaf6'},flowchart:{useMaxWidth:true,htmlLabels:true,curve:'basis'},sequence:{useMaxWidth:true,wrap:true,width:190},er:{useMaxWidth:true,layoutDirection:'LR'}});
 let n=0;const draw=async el=>{if(el.dataset.done)return;el.dataset.done='1';const src=el.textContent;try{const r=await mermaid.render('mmd'+(++n),src);const box=el.parentElement;box.innerHTML=r.svg;window.KAORI_MERMAID.ok++;addTools(box)}
  catch(err){el.parentElement.classList.add('err');window.KAORI_MERMAID.errors.push({i:n,msg:String(err&&err.message||err).slice(0,300),src:src.slice(0,200)});document.querySelectorAll('body>svg[id^=dmmd],#dmmd'+n).forEach(x=>x.remove())}};
 const els=[...document.querySelectorAll('pre.mermaid')];window.KAORI_MERMAID.total=els.length;
 if(location.search.includes('renderall')){(async()=>{for(const el of els)await draw(el);window.KAORI_MERMAID.done=true})()}
 else if('IntersectionObserver'in window){const mo=new IntersectionObserver(es=>{for(const e of es)if(e.isIntersecting){mo.unobserve(e.target);draw(e.target)}},{rootMargin:'600px'});els.forEach(el=>mo.observe(el))}
 else els.forEach(draw);
 window.addEventListener('beforeprint',()=>els.forEach(draw))}
else document.querySelectorAll('.diagram').forEach(d=>d.classList.add('err'));
document.querySelectorAll('figure.mockup,figure.bpmn').forEach(addTools);
})();

(function(){
const G=window.KAORI_GLOSSARY||{};const tip=document.createElement('div');tip.id='termtip';document.body.appendChild(tip);
function show(el){const k=el.dataset.term,g=G[k];if(!g)return;
 tip.innerHTML='';const b=document.createElement('b');b.textContent=k;tip.appendChild(b);
 if(g.en&&g.en!==k){const i=document.createElement('i');i.textContent=g.en;tip.appendChild(i)}
 const s=document.createElement('span');s.textContent=g.vi||'';tip.appendChild(s);
 const r=el.getBoundingClientRect();tip.style.left='0px';tip.style.top='0px';tip.classList.add('on');
 const w=tip.offsetWidth,h=tip.offsetHeight;let x=r.left+window.scrollX,y=r.bottom+window.scrollY+7;
 if(x+w>window.scrollX+document.documentElement.clientWidth-12)x=window.scrollX+document.documentElement.clientWidth-w-12;
 if(r.bottom+h+16>window.innerHeight)y=r.top+window.scrollY-h-7;
 tip.style.left=Math.max(8,x)+'px';tip.style.top=y+'px'}
function hide(){tip.classList.remove('on')}
document.addEventListener('mouseover',e=>{const t=e.target.closest&&e.target.closest('.term');if(t)show(t)});
document.addEventListener('mouseout',e=>{if(e.target.closest&&e.target.closest('.term'))hide()});
document.addEventListener('focusin',e=>{const t=e.target.closest&&e.target.closest('.term');if(t)show(t)});
document.addEventListener('focusout',hide);
})();
