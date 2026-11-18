// Offline fixture: native preview and upload functions, simulated transport only.
const p=arguments[0];
window.__graphicalAssetsFixture=true;
window.g_AppId=42;
const data = new WeakMap(), events = new WeakMap();
const getData = e => { if (!data.has(e)) data.set(e, {}); return data.get(e); };
const getEvents = e => { if (!events.has(e)) events.set(e, {}); return events.get(e); };
const elements = value => {
    if (value instanceof Q) return Array.from(value);
    if (typeof value === 'string') {
        if (value.startsWith('<')) { const t = document.createElement('template'); t.innerHTML = value; return Array.from(t.content.children); }
        return Array.from(document.querySelectorAll(value));
    }
    return value ? [value] : [];
};
class Q extends Array {
    static get [Symbol.species]() { return Array; }
    constructor(value) { super(); this.push(...elements(value)); }
    find(selector) { return new QResult(this.flatMap(e => Array.from(e.querySelectorAll(selector.replace(/:selected/g, ':checked'))))); }
    appendTo(value) { for(const e of elements(value))e.append(...this);return this; }
    prependTo(value) { for(const e of elements(value))e.prepend(...this);return this; }
    children() { return new QResult(this.flatMap(e=>[...e.children])); }
    parent() { return new QResult(this.map(e=>e.parentElement)); }
    remove() {this.forEach(e=>e.remove());return this;}
    ajaxComplete(fn) {window.fixtureComplete=fn;return this;}
    closest(selector) { return new QResult(this.map(e => e.closest(selector)).filter(Boolean)); }
    data(key, value) { if (arguments.length === 1) return getData(this[0])[key]; this.forEach(e => { getData(e)[key] = value; }); return this; }
    attr(key, value) { if (arguments.length === 1) return this[0].getAttribute(key); this.forEach(e => e.setAttribute(key, value)); return this; }
    prop(key, value) { if (arguments.length === 1) return this[0][key]; this.forEach(e => { e[key] = value; }); return this; }
    val(value) { return arguments.length ? this.prop('value', value) : this[0]?.value; }
    text(value) { return arguments.length ? this.prop('textContent', value) : this[0].textContent; }
    addClass(c) { this.forEach(e => e.classList.add(c)); return this; }
    removeClass(c) { this.forEach(e => e.classList.remove(c)); return this; }
    hide() { this.forEach(e => { e.style.display = 'none'; }); return this; }
    show() { this.forEach(e => { e.style.display = ''; }); return this; }
    is(selector) { return selector === ':visible' ? this.some(e=>e.getClientRects().length>0) : false; }
    css(values) { this.forEach(e => Object.assign(e.style, values)); return this; }
    change() { this.forEach(e => e.dispatchEvent(new Event('change', {bubbles:true}))); return this; }
    empty() { this.forEach(e => e.replaceChildren()); return this; }
    append(value) { this[0].append(...elements(value)); return this; }
    prepend(value) { this[0].prepend(...elements(value)); return this; }
    bind(type, handler) {
        for (const e of this) {
            (getEvents(e)[type] ||= []).push({handler});
            e.addEventListener(type, event => handler({target:event.target,currentTarget:e,originalEvent:event,
                stopPropagation:()=>event.stopPropagation(),preventDefault:()=>event.preventDefault()}));
        }
        return this;
    }
    on(type, handler) { getEvents(this[0])[type] = [{handler}]; return this; }
    off(type) { delete getEvents(this[0])[type]; return this; }
    serialize() { return new URLSearchParams(new FormData(this[0])).toString(); }
}
class QResult extends Q { constructor(es) { super(); this.push(...es); } }
window.$J = window.jQuery = (value, attributes) => {
    const q = new Q(value);
    if (attributes) for (const [key, v] of Object.entries(attributes)) q.attr(key, v);
    return q;
};
$J._data = (e, key) => key === 'events' ? getEvents(e) : null;
$J.each = (obj, fn) => Object.entries(obj).forEach(([k,v]) => fn(k,v));
HTMLElement.prototype.show = function() { this.style.display = ''; };
HTMLElement.prototype.hide = function() { this.style.display = 'none'; };

for(const [n,s] of Object.entries(p.sources))window[n]=(0,eval)('('+s+')');
window.g_ImageTypes=JSON.parse(p.types_json);
window.g_nNextUploadPreviewID=0;
window.g_sessionID='offline-fixture-secret';
window.GetSupportedLanguages=()=>({english:'English',french:'French'});
$J.inArray=(v,a)=>a.indexOf(v);
$J.parseJSON=JSON.parse;
const storage=new Map();Object.defineProperty(window,'sessionStorage',{value:{getItem:k=>storage.get(k)||null,setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)}});
window.fixtureRequests=[];
window.fixtureAlert=null;
window.alert=s=>window.fixtureAlert=s;
$J.ajax=settings=>{
    const entries=[...settings.data.entries()];
    window.fixtureRequests.push({url:settings.url,type:settings.type,fields:entries.map(([k,v])=>({key:k,filename:v instanceof File?v.name:null,size:v instanceof Blob?v.size:null}))});
    // Keep the data URL fixture instead of executing the native redirect callback.
    window.fixtureComplete?.(null,{status:200,responseText:'{"success":1}'},settings);
};
const props=JSON.stringify({itemid:'7',apptype:'Game',altasset:'',altpostfix:''}).replace(/"/g,'&quot;');
document.body.innerHTML=`<form id="gameform" action="https://partner.steamgames.com/admin/game/save/7"></form><div id="tab_graphicalassets_content"><input type="radio" id="override_base" name="override" value="base" checked>
<div id="game_image_drop"><div class="drag_and_drop_contents"><div id="game_image_drop_preview"></div><div id="image_upload_btn" onclick="SubmitImageUpload( 7, 'Game', '', '', 0 );">Upload</div></div></div>
<div data-featuretarget="storeadmin-graphicalassets-confirmdialog" data-props="${props}"></div><div id="screenshot_container"></div>
${Object.entries(p.slots).map(([k,v])=>{const u='https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/42/old/'+k+'.jpg';return `<div class="image_type_section"><img id="${v.selector.slice(1)}" src="${u}">${k==='page_background'?'':`<a onclick='SetImageSrc("preview", "${u}"); return false;'>English</a>`}</div>`;}).join('')}</div><div id="AdminLoading"></div><div id="AdminLoadingBG"></div>`;
window.ShowImageConfirmationDialog=images=>{
 const d=document.createElement('form');d.setAttribute('role','dialog');
 d.innerHTML=`<div role="heading">${p.dialog_title}</div><div class="DialogBodyText">${images.map(v=>{
 const slot=Object.values(p.slots).find(s=>s.image_type===v.image_def.name);
 return `<div><div>${v.image_def.name}</div><img src="${v.image_src}">${slot.rules.map(r=>`<div role="checkbox"><div class="DialogCheckbox"></div><div>${r}</div></div>`).join('')}</div>`;
 }).join('')}</div><button type="submit" class="Disabled">${p.confirm_text}</button>`;
 d.querySelectorAll('[role=checkbox]').forEach(c=>c.onclick=()=>{c.querySelector('.DialogCheckbox').classList.toggle('Active');setTimeout(()=>d.querySelector('button').classList.toggle('Disabled',!!d.querySelector('.DialogCheckbox:not(.Active)')),10);});
 d.onsubmit=e=>{e.preventDefault();if(!d.querySelector('button').classList.contains('Disabled')){d.remove();SubmitImageUpload(7,'Game','','',1);}};
 document.body.append(d);
};
return {ready:true};
