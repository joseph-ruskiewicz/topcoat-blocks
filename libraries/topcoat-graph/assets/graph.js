// Optional browser controls for server-rendered Topcoat Graph charts.
(() => {
  if (window.TopcoatGraph) return;
  const all = (root, selector) => [...root.querySelectorAll(selector)];
  const clamp = (n, lo, hi) => Math.max(lo, Math.min(hi, n));
  const initialized = new WeakSet();
  const style = document.createElement("style");
  style.textContent = `
    [data-brush] input{position:absolute;inset:0;width:100%;height:100%;margin:0;appearance:none;background:transparent;pointer-events:none}
    [data-brush] input::-webkit-slider-thumb{appearance:none;width:14px;height:34px;border-radius:4px;background:var(--foreground);cursor:ew-resize;pointer-events:auto}
    [data-brush] input::-moz-range-thumb{width:14px;height:34px;border-radius:4px;background:var(--foreground);cursor:ew-resize;pointer-events:auto}
    [data-brush] input:focus-visible{outline:2px solid currentColor;z-index:1}
    [data-chart-controls] [data-linked]{background:color-mix(in srgb,currentColor 10%,transparent)}
    [data-chart-controls] [data-clipped]{display:none!important}
    [data-chart-controls] [data-drag]{position:absolute;inset:0;pointer-events:none;background:color-mix(in srgb,currentColor 14%,transparent)}
    [data-live-points] span{position:absolute;width:8px;height:8px;border-radius:50%;background:currentColor;transform:translate(-50%,-50%)}
    [data-live-points] span:is(:hover,:focus)::before{content:attr(aria-label);position:absolute;bottom:12px;left:50%;transform:translateX(-50%);background:var(--background);color:var(--foreground);padding:3px 6px;white-space:nowrap;border:1px solid var(--border);border-radius:5px;z-index:1}`;
  document.head.append(style);

  function controls(root) {
    const charts = all(root, '[role="figure"]').map(figure => {
      const plot = figure.querySelector('[data-chart="plot"]');
      const bands = all(figure, '[data-chart="hit-band"]');
      const svg = plot?.querySelector("svg");
      if (!bands.length || !svg) return null;
      const horizontal = !!bands[0].style.height;
      const position = horizontal ? "top" : "left";
      const labels = all(figure, '[data-chart="category"],[data-chart="value-label"],[data-chart="reference-dot"],[data-chart="error-bar"]')
        .map(el => ({el, at:parseFloat(el.style[position].replace("calc(", "")), original:el.style.cssText}));
      return {plot, bands, svg, horizontal, position, labels,
        rows:all(figure, "tbody tr"), tips:all(plot, '[role="tooltip"]')};
    }).filter(Boolean);
    if (!charts.length) return;
    const names = charts[0].bands.map(el => el.ariaLabel);
    const count = names.length;
    const start = root.querySelector("[data-start]");
    const end = root.querySelector("[data-end]");
    const tools = root.querySelector("[data-range-tools]");
    let first = 0, last = count - 1;
    if (start) {
      // The overview follows the first series, including missing and formatted cells.
      const values = charts[0].rows.map(row => Number(row.cells[1]?.textContent.replace(/[^0-9.e+-]/gi, "")) || 0);
      const peak = values.reduce((v,n) => Math.max(v,Math.abs(n)),1);
      const line = values.map((v,i) => "L"+((i+.5)*100/count)+","+(31-29*Math.abs(v)/peak)).join("");
      root.querySelector("[data-brush] path").setAttribute("d","M0,32"+line+"L100,32Z");
      start.max = end.max = count - 1;
      start.oninput = () => apply(Math.min(+start.value,last),last);
      end.oninput = () => apply(first,Math.max(+end.value,first));
    }
    function apply(a,b,emit=true) {
      first = clamp(Math.round(a),0,count-1);
      last = clamp(Math.round(b),first,count-1);
      const size = last-first+1;
      if (start) {
        start.value = first; end.value = last;
        start.setAttribute("aria-valuetext",names[first]);
        end.setAttribute("aria-valuetext",names[last]);
        const selection = root.querySelector("[data-brush] rect");
        selection.setAttribute("x",100*first/count);
        selection.setAttribute("width",100*size/count);
      }
      if (tools) {
        tools.querySelector("output").textContent = names[first]+" – "+names[last];
        tools.querySelector("[data-reset]").disabled = size === count;
        const zoomIn = tools.querySelector("[data-zoom-in]");
        if (zoomIn) {
          zoomIn.disabled = size <= 1;
          tools.querySelector("[data-zoom-out]").disabled = size === count;
        }
      }
      for (const {plot,bands,svg,horizontal,position,labels,rows,tips} of charts) {
        if (bands.length !== count) continue;
        const offset = 100*first/count, extent = 100*size/count;
        svg.setAttribute("viewBox",horizontal ? [0,offset,100,extent].join(" ") : [offset,0,extent,100].join(" "));
        svg.style.overflow = size===count ? "" : "hidden";
        const transform = v => (v-offset)*100/extent;
        for (const {el,at,original} of labels) {
          el.style.cssText=original;
          if (!Number.isFinite(at)) continue;
          const pos=transform(at);
          el.toggleAttribute("data-clipped",pos<0 || pos>100);
          el.style[position] = el.dataset.chart==="error-bar" ? "calc("+pos+"% - 5px)" : pos+"%";
          if (!horizontal && el.dataset.chart==="category") el.style.maxWidth=100/size+"%";
        }
        bands.forEach((band,i) => {
          const outside=i<first || i>last;
          band.hidden=outside;
          if (rows[i]) rows[i].hidden=outside;
          band.style[position]=100*(i-first)/size+"%";
          band.style[horizontal?"height":"width"]=100/size+"%";
          if (tips[i]) {
            tips[i].toggleAttribute("data-clipped",outside);
            const center=(i-first+.5)*100/size;
            tips[i].style[position]=center+"%";
            if (!horizontal) {
              tips[i].style.translate=center>50?"-100% -50%":"0 -50%";
              tips[i].style.marginLeft=center>50?"-6px":"6px";
              tips[i].style.maxWidth="calc("+Math.max(center,100-center)+"% - 8px)";
            }
          }
        });
      }
      if (emit) root.dispatchEvent(new CustomEvent("chartrange",{bubbles:true,detail:{start:first,end:last}}));
    }
    if (tools) {
      tools.onclick = e => {
        if (e.target.hasAttribute("data-reset")) return apply(0,count-1);
        const dir=e.target.hasAttribute("data-zoom-in") ? .5 : e.target.hasAttribute("data-zoom-out") ? 2 : 0;
        if (!dir) return;
        const size = clamp(Math.floor((last-first+1)*dir),1,count);
        const left = clamp(Math.floor((first+last-size+1)/2),0,count-size);
        apply(left,left+size-1);
      };
      const windowSize=+root.dataset.window;
      apply(windowSize ? count-windowSize : 0,count-1,false);
    }
    for (const {plot,bands,horizontal,position} of charts) {
      if (root.dataset.zoom==="true") {
        plot.style.touchAction=horizontal?"pan-x":"pan-y";
        plot.style.cursor="crosshair";
        const coord=e=>{
          const box=plot.getBoundingClientRect();
          return clamp(horizontal?(e.clientY-box.top)/box.height:(e.clientX-box.left)/box.width,0,1);
        };
        plot.addEventListener("pointerdown",e=>{
          if (e.button!==0 || !e.isPrimary) return;
          const origin=coord(e);
          const shade=document.createElement("div");
          shade.dataset.drag="";
          plot.append(shade);
          plot.setPointerCapture(e.pointerId);
          plot.onpointermove=ev=>{
            const now=coord(ev);
            shade.style[position]=100*Math.min(origin,now)+"%";
            shade.style[horizontal?"height":"width"]=100*Math.abs(now-origin)+"%";
          };
          const finish=ev=>{
            shade.remove();
            plot.onpointermove=plot.onpointerup=plot.onpointercancel=plot.onlostpointercapture=null;
            if(ev.type!=="pointerup") return;
            const now=coord(ev), span=last-first+1;
            if (Math.abs(now-origin)>.025)
              apply(first+Math.floor(Math.min(origin,now)*span),Math.min(last,first+Math.floor(Math.max(origin,now)*span)));
          };
          plot.onpointerup=plot.onpointercancel=plot.onlostpointercapture=finish;
        });
      }
      if(root.dataset.sync!=="true") continue;
      const clear=()=>{
        for(const el of all(root,"[data-linked]")){
          el.removeAttribute("data-linked");
          if(el.role==="tooltip") el.hidden=true;
        }
      };
      for(const band of bands) {
        const show=()=>{
          clear();
          for(const peer of charts){
            if(peer.plot===plot) continue;
            const j=peer.bands.findIndex(b=>!b.hidden && b.ariaLabel===band.ariaLabel);
            if(j<0) continue;
            peer.bands[j].dataset.linked="";
            if(peer.tips[j]) {
              peer.tips[j].dataset.linked="";
              peer.tips[j].hidden=false;
            }
          }
        };
        band.addEventListener("mouseenter",show);
        band.addEventListener("focus",show);
        band.addEventListener("blur",clear);
      }
      plot.addEventListener("mouseleave",clear);
    }
  }

  function live(root) {
    const points=root.querySelector("[data-live-points]");
    const figure=root.querySelector('[role="figure"]');
    const line=figure.querySelector('[data-chart="line"]');
    const area=figure.querySelector('[data-chart="area"]');
    const axis=root.querySelector("[data-live-axis]");
    const body=figure.querySelector("tbody");
    const toggle=root.querySelector("[data-pause]");
    const data=all(root.querySelector("template").content,"span").map(el=>({label:el.textContent,value:+el.dataset.value}));
    let frame;
    function paint(){
      frame=null;
      if(root.dataset.paused==="true") return;
      const values=data.map(d=>d.value);
      const min=Math.min(...values), max=Math.max(...values);
      const path=[];
      body.replaceChildren(); points.replaceChildren(); axis.replaceChildren();
      data.forEach(({label,value},i)=>{
        const x=100*(i+.5)/data.length;
        const y=max===min?50:92-84*(value-min)/(max-min);
        path.push(x+","+y);
        const dot=document.createElement("span");
        dot.tabIndex=0; dot.role="img"; dot.ariaLabel=label+" · "+value;
        dot.style.left=x+"%"; dot.style.top=y+"%"; dot.style.color=getComputedStyle(line).stroke;
        points.append(dot);
        const row=body.insertRow();
        const th=document.createElement("th");
        th.scope="row"; th.textContent=label; row.append(th);
        row.insertCell().textContent=value;
      });
      const d=path.length?"M"+path.join("L"):"";
      line.setAttribute("d",d);
      if(area) area.setAttribute("d",d?d+"L"+(100-50/data.length)+",100L"+50/data.length+",100Z":"");
      root.querySelector("[data-latest]").textContent=data.length?data.at(-1).value:"Waiting for data";
      for(const sample of data.length>1?[data[0],data.at(-1)]:data){
        const name=document.createElement("span"); name.textContent=sample.label;axis.append(name);
      }
    }
    toggle.onclick=()=>{
      const pause=root.dataset.paused!=="true";
      root.dataset.paused=String(pause);
      toggle.textContent=pause?"Resume":"Pause";
      if(!pause)paint();
    };
    root.addEventListener("chartappend",({detail})=>{
      if(typeof detail?.label!=="string" || !Number.isFinite(detail.value))return;
      data.push({label:detail.label,value:detail.value});
      if(data.length>+root.dataset.capacity)data.shift();
      if(!frame && root.dataset.paused!=="true")frame=requestAnimationFrame(paint);
    });
    const paused=root.dataset.paused;
    root.dataset.paused="false";paint();root.dataset.paused=paused;
  }

  function csv(figure){
    const field=value=>{
      const text=value.trim();
      const safe=/^[=+@-]/.test(text)&&!Number.isFinite(Number(text))?"'"+text:text;
      return '"'+safe.replaceAll('"','""')+'"';
    };
    const rows=all(figure,"table tr").filter(r=>!r.hidden);
    if(!rows.length)throw new Error("No data to export");
    return new Blob([rows.map(row=>[...row.cells].map(cell=>field(cell.textContent)).join(",")).join("\r\n")],{type:"text/csv;charset=utf-8"});
  }

  // Rebuild a portable vector drawing. Only drawing primitives and computed
  // presentation properties are copied, never scripts or HTML event handlers.
  function artwork(figure){
    const ns="http://www.w3.org/2000/svg";
    function make(name,attrs={}){
      const el=document.createElementNS(ns,name);
      for(const [k,v] of Object.entries(attrs))el.setAttribute(k,v);
      return el;
    }
    const bounds=figure.getBoundingClientRect(), pad=16;
    const width=Math.ceil(bounds.width)+pad*2,height=Math.ceil(bounds.height)+pad*2+28;
    const out=make("svg",{width,height,viewBox:"0 0 "+width+" "+height});
    const theme=getComputedStyle(figure);
    out.append(make("rect",{width,height,fill:theme.getPropertyValue("--background").trim()||"white"}));
    const heading=make("text",{x:pad,y:26,fill:theme.color,"font-size":15,"font-family":"sans-serif"});
    heading.textContent=figure.ariaLabel;
    out.append(heading);
    const xy=el=>{
      const b=el.getBoundingClientRect();
      return {x:b.left-bounds.left+pad,y:b.top-bounds.top+pad+28,width:b.width,height:b.height};
    };
    function copy(el) {
      if(!["svg","g","path","rect","circle","line","polyline","polygon","text","defs","linearGradient","stop"].includes(el.localName))return null;
      const style=getComputedStyle(el);
      if(style.display==="none" || style.visibility==="hidden")return null;
      const node=make(el.localName);
      for(const attr of ["d","id","x","y","x1","x2","y1","y2","cx","cy","r","rx","ry","points","width","height","transform","viewBox","preserveAspectRatio","offset","vector-effect","text-anchor","dominant-baseline","paint-order"]){
        if(el.hasAttribute(attr))node.setAttribute(attr,el.getAttribute(attr));
      }
      for(const key of ["stroke","stroke-width","stroke-dasharray","stroke-linecap","stroke-linejoin","fill","fill-opacity","fill-rule","stop-color","stop-opacity","opacity","font-size","font-weight","overflow"]){
        const val=style.getPropertyValue(key);
        if(val && (!val.includes("url(")||/^url\(["']?#/.test(val)))node.setAttribute(key,val);
      }
      if(el.localName==="text")node.textContent=el.textContent;
      for(const child of el.children){
        const part=copy(child); if(part)node.append(part);
      }
      return node;
    }
    for(const el of all(figure,'[data-chart="grid-line"],[data-chart="reference-area"],svg,[data-chart="reference-line"],[data-chart="reference-dot"],[data-chart="error-bar"],[data-live-points] span')){
      if(!el.getClientRects().length)continue;
      const b=xy(el), css=getComputedStyle(el);
      if(el.localName==="svg"){
        const drawing=copy(el);
        if(!drawing)continue;
        for(const [k,v] of Object.entries(b))drawing.setAttribute(k,v);
        out.append(drawing);
      }else{
        const fill=css.backgroundColor==="rgba(0, 0, 0, 0)"?css.borderColor:css.backgroundColor;
        out.append(make("rect",{...b,width:Math.max(1,b.width),height:Math.max(1,b.height),fill,rx:parseFloat(css.borderRadius)||0}));
      }
    }
    const labelSelector='[data-chart="tick"],[data-chart="category"],[data-chart="value-label"],[data-chart^="reference-"] span,[data-chart="center"] > *,[data-chart="legend-item"],[data-live-axis] span';
    for(const el of all(figure,labelSelector)){
      if(!el.getClientRects().length || el.querySelector("input:not(:checked)"))continue;
      const b=xy(el),style=getComputedStyle(el);
      const text=make("text",{x:b.x+b.width/2,y:b.y+b.height/2,"text-anchor":"middle","dominant-baseline":"central","font-family":"sans-serif","font-size":style.fontSize,fill:style.color});
      text.textContent=el.textContent.trim();out.append(text);
    }
    return {width,height,blob:new Blob([new XMLSerializer().serializeToString(out)],{type:"image/svg+xml;charset=utf-8"})};
  }

  async function bitmap({width,height,blob}){
    const url=URL.createObjectURL(blob);
    try{
      const image=new Image();
      image.src=url;
      await image.decode();
      const canvas=document.createElement("canvas");
      canvas.width=width*2;canvas.height=height*2;
      canvas.getContext("2d").drawImage(image,0,0,canvas.width,canvas.height);
      return await new Promise((resolve,reject)=>canvas.toBlob(b=>b?resolve(b):reject(new Error("Could not encode PNG"))));
    }finally{URL.revokeObjectURL(url);}
  }
  async function download(root,format){
    const status=root.querySelector("[data-export-status]");
    try{
      const figure=root.querySelector('[role="figure"]');
      if(!figure)throw new Error("No chart to export");
      const blob=format==="CSV"?csv(figure):format==="PNG"?await bitmap(artwork(figure)):artwork(figure).blob;
      const link=document.createElement("a");
      link.href=URL.createObjectURL(blob);
      link.download=(root.dataset.chartExport||"chart")+"."+format.toLowerCase();
      link.click();
      setTimeout(()=>URL.revokeObjectURL(link.href),30000);
      status.textContent=format+" ready";
    }catch(error){status.textContent=error.message;}
  }
  document.addEventListener("click",event=>{
    const button=event.target.closest("[data-download]");
    const root=button?.closest("[data-chart-export]");
    if(root)download(root,button.dataset.download);
  });
  function mount(parent){
    for(const root of all(parent,"[data-chart-controls],[data-live-chart]")){
      if(initialized.has(root))continue;
      initialized.add(root);
      if(root.hasAttribute("data-live-chart"))live(root);
      else controls(root);
    }
  }
  window.TopcoatGraph={mount,append(root,label,value){
    root.dispatchEvent(new CustomEvent("chartappend",{detail:{label,value}}));
  }};
  if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",()=>mount(document));
  else mount(document);
})();
