use topcoat::view::Child;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// An interactive surface for arranging and connecting workflow steps.
#[component]
pub async fn workflow_canvas(
    cx: &Cx,
    /// Accessible diagram name.
    label: &str,
    /// Height in pixels.
    #[default(300)]
    height: u32,
    /// Center the graph on first display.
    #[default(true)]
    fit: bool,
    /// Prevent moving or connecting steps.
    #[default]
    read_only: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
    /// Content rendered inside the component.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="workflow-canvas"
            class=(class!(
                "relative isolate w-full min-w-0 touch-none select-none overflow-hidden rounded-xl border border-border bg-muted/30 text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            aria-label=(label)
            tabindex="0"
            data-fit=(fit.to_string())
            data-readonly=(read_only.to_string())
            style=(format!(
                "container-type:inline-size;height:{}px;background-image:radial-gradient(color-mix(in srgb,currentColor 16%,transparent) 1px,transparent 1px);background-size:18px 18px",
                height.max(140),
            ))
        >
            (child)
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const all = selector => [...root.querySelectorAll(selector)];
                    const nodes = all('[data-slot="workflow-node"]');
                    const edges = all('[data-slot="workflow-edge"]');
                    const byId = new Map(nodes.map(n => [n.dataset.node,n]));
                    const connection = root.querySelector('[data-slot="workflow-connection"]');
                    const status = connection?.querySelector('[role=status]');
                    const immutable = root.dataset.readonly === "true";
                    let locked = immutable, scale = 1, dx = 0, dy = 0, selected, drag, source;
                    let autoFit = root.dataset.fit === "true";
                    const pos = n => ({id:n.dataset.node, x:Number(n.dataset.x), y:Number(n.dataset.y)});
                    const emit = (name, detail) => root.dispatchEvent(new CustomEvent("workflow"+name,{detail,bubbles:true,cancelable:true}));
                    function anchor(n, output) {
                        const p = pos(n);
                        return [dx + (p.x + (output ? n.offsetWidth : 0))*scale, dy + (p.y + n.offsetHeight/2)*scale];
                    }
                    function draw(svg, a, b) {
                        const [x,y] = a, [u,v] = b;
                        const bend = Math.max(36, Math.abs(u-x)/2);
                        const straight = svg.dataset.straight === "true";
                        const [line, arrow] = svg.querySelectorAll("path");
                        line.setAttribute("d", "M"+a+(straight ? " L" : " C"+(x+bend)+","+y+" "+(u-bend)+","+v+" ")+b);
                        const angle = straight ? Math.atan2(v-y,u-x)*180/Math.PI : 0;
                        arrow?.setAttribute("transform","translate("+b+") rotate("+angle+")");
                        const label = svg.querySelector("text");
                        label?.setAttribute("x",(x+u)/2);
                        label?.setAttribute("y",(y+v)/2-5);
                    }
                    function render() {
                        for (const n of nodes) {
                            const p = pos(n);
                            n.style.left = dx+p.x*scale+"px";
                            n.style.top = dy+p.y*scale+"px";
                            n.style.transform = "scale("+scale+")";
                            n.style.outline = n===selected ? "2px solid currentColor" : "";
                            n.querySelector("[data-select]").setAttribute("aria-pressed",String(n===selected));
                            n.querySelectorAll("[data-port]").forEach(port => port.disabled = locked);
                        }
                        for (const svg of edges) {
                            const a = byId.get(svg.dataset.from), b = byId.get(svg.dataset.to);
                            svg.style.visibility = a && b ? "visible" : "hidden";
                            if (a && b) draw(svg,anchor(a,true),anchor(b,false));
                        }
                        all("[data-zoom]").forEach(el => el.textContent = Math.round(scale*100)+"%");
                        all('[data-command="lock"]').forEach(btn => {
                            btn.textContent = immutable ? "Read only" : locked ? "Unlock" : "Lock";
                            btn.disabled = immutable;
                            btn.setAttribute("aria-pressed",String(locked));
                        });
                    }
                    function fit() {
                        if (!root.clientWidth || !nodes.length) return;
                        const left = Math.min(...nodes.map(n => pos(n).x));
                        const top = Math.min(...nodes.map(n => pos(n).y));
                        const w = Math.max(...nodes.map(n => pos(n).x+n.offsetWidth))-left;
                        const h = Math.max(...nodes.map(n => pos(n).y+n.offsetHeight))-top;
                        scale = Math.max(.1,Math.min(1,(root.clientWidth-40)/w,(root.clientHeight-112)/h));
                        dx = (root.clientWidth-w*scale)/2-left*scale;
                        dy = (root.clientHeight-h*scale)/2-top*scale;
                    }
                    function cancel(message) {
                        source = null;
                        if (!connection) return;
                        connection.querySelector("path").removeAttribute("d");
                        status.textContent = message || (connection.dataset.disabled === "true" ? "Connections disabled" : connection.dataset.hint);
                    }
                    function command(key) {
                        cancel();
                        if (key==="lock" && !immutable) locked = !locked;
                        if (key==="fit") { autoFit = true; fit(); }
                        if (key==="in" || key==="out") {
                            autoFit = false;
                            const next = Math.max(.1, Math.min(3,scale*(key==="in" ? 1.25 : .8)));
                            dx += (root.clientWidth/2-dx)*(1-next/scale);
                            dy += (root.clientHeight/2-dy)*(1-next/scale);
                            scale = next;
                        }
                        render();
                    }
                    function select(n) {
                        selected = n;
                        render();
                        if (n) emit("select",pos(n));
                    }
                    function move(n,x,y) {
                        autoFit = false;
                        n.dataset.x = Math.round(x);
                        n.dataset.y = Math.round(y);
                        render();
                    }
                    function start(n) {
                        if (locked) return;
                        source = n;
                        status.textContent = "Choose an input · Esc to cancel";
                        const a = anchor(n,true);
                        draw(connection,a,[a[0]+42,a[1]]);
                    }
                    function connect(n) {
                        if (!source || locked) return;
                        const from = source.dataset.node, to = n.dataset.node;
                        if (from===to || edges.some(e => e.dataset.from===from && e.dataset.to===to)) return cancel("Choose a different link");
                        if (!emit("connect",{from,to})) return cancel("Link declined");
                        const ns = "http://www.w3.org/2000/svg";
                        const svg = document.createElementNS(ns,"svg");
                        svg.dataset.from = from;
                        svg.dataset.to = to;
                        svg.dataset.slot = "workflow-edge";
                        svg.setAttribute("aria-label",from+" to "+to);
                        svg.style.cssText = "position:absolute;inset:0;width:100%;height:100%;pointer-events:none";
                        svg.innerHTML = '<path stroke="currentColor" stroke-width="2" fill="none"/><path fill="currentColor" d="M0 0 L-9 -5 L-9 5 Z"/>';
                        root.append(svg);
                        edges.push(svg);
                        cancel("Connected "+from+" to "+to);
                        render();
                    }
                    for (const n of nodes) {
                        const title = n.querySelector("[data-select]");
                        title.onclick = () => select(n);
                        if (!connection || connection.dataset.disabled==="true" || immutable) continue;
                        n.style.paddingInline = "22px";
                        for (const kind of ["input","output"]) {
                            const port = document.createElement("button");
                            port.type = "button";
                            port.dataset.port = kind;
                            port.setAttribute("aria-label",title.textContent+" "+kind);
                            port.style.cssText = "position:absolute;top:50%;transform:translate("+(kind==="input"?"-50%":"50%")+",-50%);width:clamp(22px, 110px - 21cqw, 36px);aspect-ratio:1;border-radius:50%;background:currentColor;border:4px solid var(--background,white);"+(kind==="input"?"left":"right")+":0";
                            port.onclick = () => kind==="output" ? start(n) : connect(n);
                            n.append(port);
                        }
                    }
                    all("[data-command]").forEach(button => button.onclick = () => command(button.dataset.command));
                    const nodeOf = el => el.closest("[data-node]");
                    const movable = n => !locked && n.dataset.locked!=="true";
                    root.onkeydown = e => {
                        if (e.key==="Escape") { cancel(); drag = null; return; }
                        if (e.target!==root && !e.target.matches("[data-select]")) return;
                        const delta = {ArrowLeft:[-10,0],ArrowRight:[10,0],ArrowUp:[0,-10],ArrowDown:[0,10]}[e.key];
                        const key = {"+":"in","=":"in","-":"out",Home:"fit"}[e.key];
                        if (!delta && !key) return;
                        e.preventDefault();
                        if (key) return command(key);
                        const n = nodeOf(e.target);
                        if (!n) { autoFit=false; dx+=delta[0]; dy+=delta[1]; render(); }
                        else if (movable(n)) { move(n,pos(n).x+delta[0],pos(n).y+delta[1]); emit("move",pos(n)); }
                    };
                    root.onpointerdown = e => {
                        if (e.button!==0 || !e.isPrimary) return;
                        const el=e.target, n=nodeOf(el);
                        if (el.dataset.port==="output" && !locked) { start(n); return; }
                        if (el!==root && !el.matches("[data-select]")) return;
                        if (n && !movable(n)) return;
                        cancel();
                        const {x,y}=n ? pos(n) : {x:dx,y:dy};
                        drag={n,x,y,px:e.clientX,py:e.clientY,id:e.pointerId};
                        el.setPointerCapture(e.pointerId);
                    };
                    root.onpointermove = e => {
                        if (source) {
                            const box=root.getBoundingClientRect();
                            draw(connection,anchor(source,true),[e.clientX-box.left,e.clientY-box.top]);
                        }
                        if (!drag || drag.id!==e.pointerId) return;
                        const x=e.clientX-drag.px, y=e.clientY-drag.py;
                        if (!drag.moved && Math.hypot(x,y)<3) return;
                        drag.moved=true;
                        if (drag.n) move(drag.n,drag.x+x/scale,drag.y+y/scale);
                        else {autoFit=false;dx=drag.x+x;dy=drag.y+y;render();}
                    };
                    root.onpointerup = e => {
                        if (source) {
                            const target=document.elementFromPoint(e.clientX,e.clientY);
                            if (target?.dataset.port==="input" && root.contains(target)) connect(nodeOf(target));
                        }
                        if (drag?.moved && drag.n) emit("move",pos(drag.n));
                        drag=null;
                    };
                    root.onpointercancel = () => {drag=null;cancel();};
                    const observer = new ResizeObserver(() => {if (autoFit) fit();render();});
                    observer.observe(root);
                    nodes.forEach(n => observer.observe(n));
                    if (autoFit) fit();
                    render();
                })();
            "#,
                ))
            </script>
        </section>
    })
}
