// Offline native editor simulator. AJAX and cloud storage never contact a server.
const p = arguments[0];
window.g_AppId = 42;
window.g_sessionID = 'offline-fixture';
window.g_rgRelatedMovies = {};
for (const [name, source] of Object.entries(p.sources)) window[name] = (0, eval)('(' + source + ')');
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
    find(selector) { return new QResult(this.flatMap(e => Array.from(e.querySelectorAll(selector)))); }
    closest(selector) { return new QResult(this.map(e => e.closest(selector)).filter(Boolean)); }
    data(key, value) { if (arguments.length === 1) return getData(this[0])[key]; this.forEach(e => { getData(e)[key] = value; }); return this; }
    attr(key, value) { if (arguments.length === 1) return this[0].getAttribute(key); this.forEach(e => e.setAttribute(key, value)); return this; }
    prop(key, value) { if (arguments.length === 1) return this[0][key]; this.forEach(e => { e[key] = value; }); return this; }
    val(value) { return arguments.length ? this.prop('value', value) : this[0].value; }
    text(value) { return arguments.length ? this.prop('textContent', value) : this[0].textContent; }
    addClass(c) { this.forEach(e => e.classList.add(c)); return this; }
    removeClass(c) { this.forEach(e => e.classList.remove(c)); return this; }
    hide() { this.forEach(e => { e.style.display = 'none'; }); return this; }
    show() { this.forEach(e => { e.style.display = ''; }); return this; }
    is(selector) { return selector === ':checkbox' ? this[0].type === 'checkbox' : selector === ':checked' ? this[0].checked : this[0].disabled; }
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
window.OnImageDragEnter = window.OnImageDragLeave = window.OnImageDragOver = () => {};
window.ShowAlertDialog = () => { window.fixtureAlert = true; };
window.fixtureCalls = [];
window.fixtureSaved = {};
const origin = 'https://partner.steamgames.com';
const input = (name, value, type = 'hidden', extra = '') => `<input type="${type}" name="${name}" value="${value}" ${extra}>`;
function renderCard(id, name, ready) {
    const flags = [['visibility','app[visibility][visible]',`VisibilityCheckboxChanged(${id})`],['highlight','highlighted',''],['all_ages','all_ages','']]
        .map(([prefix, field, onchange]) => {
            const key = `checkbox_${prefix}_${id}`;
            return `<a id="${key}" href="javascript:ToggleCheckbox('${key}');">${input(field,'1','hidden',`id="${key}_input" onchange="${onchange}"`)}<img id="${key}_checked"><img id="${key}_unchecked"></a>`;
        }).join('');
    const select = (name, opts) => `<select name="${name}">${Object.entries(opts).map(([v,t])=>`<option value="${v}">${t}</option>`).join('')}</select>`;
    return `<div class="movie_group" id="movie_${id}" itemid="${id}" baseitemid="7"><form method="post" action="${origin}${p.save_path}7" onsubmit="return SetMovieData( this );">
        ${input('movieItemID',id)}${input('sessionid','offline-fixture')}
        <div class="movie_processing"></div><div class="movie_error"><div class="movie_error_text"></div><div class="movie_error_retry"></div></div>
        <div class="movie_upload_ui" style="display:${ready?'none':''}"><div class="drag_and_drop">Drop trailer file here to upload</div><div class="movie_uploading"><span class="movie_upload_name"></span><span class="movie_upload_progress"></span><span class="movie_upload_status"></span></div></div>
        <div class="movie_uploaded_ui" style="display:${ready?'':'none'}"><button class="movie_delete" onclick="return ConfirmDeleteTrailer( this );">X</button><div class="movie_screenshot" style='background-image:url("https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/42/${id}/movie_232x130.jpg?t=1")'><div class="drag_and_drop">Drag 1920x1080px image here</div></div>
        <a class="movie_preview" href="https://store.steampowered.com/trailer/assets/?trailer=42/${id}/fixture/1">View Trailer</a>
        ${input('app[name]',name,'text',`class="movie_name_input" onchange="MovieNameChanged( ${id}, this )"`)}
        ${select('app[movie][category]',p.categories)}${select('app[movie][language]',Object.fromEntries(p.languages.map(l=>[l,l])))}
        ${select('app[movie][base_movie]',{'':''})}${flags}
        ${input('app[visibility][allowed_countries]','')}${input('app[visibility][restricted_countries]','')}
        <div id="checkbox_highlight_ctn_${id}"></div>
        <button type="submit" name="trailer_action">Save</button></div></form></div>`;
}
document.body.innerHTML = `<div id="tab_movies_content"><div id="movie_list_processing"></div><form id="CreateMovieForm" method="post" action="${origin}${p.create_path}7" data-fixture-item="7">${input('sessionid','offline-fixture')}${input('name','','text')}<button type="submit" onclick="return CreateMovieForApp( '#CreateMovieForm' );">Create</button></form><div id="trailer_list">${renderCard('101','Existing',true)}</div></div>`;
window.fixtureRenderCard = renderCard;
const nativeTimeout = window.setTimeout.bind(window);
window.setTimeout = (fn, ms) => nativeTimeout(fn, Math.min(ms, 30));
window.AWS = {config:{}, Credentials:function(){}, S3:function(){}};
AWS.S3.ManagedUpload = function() { this.on = () => {}; this.send = callback => setTimeout(()=>callback(null,{}),1); };
$J.ajax = options => {
    const callbacks = {};
    setTimeout(() => {
        const path = new URL(options.url).pathname;
        fixtureCalls.push({path,method:options.type});
        let response = {success:1};
        if (path === p.create_path + '7') {
            const name = new URLSearchParams(options.data).get('name');
            response = {itemid:'102', html:renderCard('102',name,false)};
        } else if (path.includes('movieuploadbegincloud')) {
            response = {success:1,target_file_path:'fixture',target_aws_region:'fixture',target_s3_bucket:'fixture'};
        } else if (path.includes('gettrailerstate')) {
            response = {success:1,state:'published',converted_trailer_path:'https://store.steampowered.com/trailer/assets/?trailer=42/102/fixture/1'};
        } else if (path === p.save_path + '7') {
            if (options.data instanceof FormData) {
                response = {screenshot:'https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/42/new/movie_232x130.jpg?t=2'};
            } else {
                const params = new URLSearchParams(options.data);
                fixtureSaved[params.get('movieItemID')] = Object.fromEntries(params);
                if (params.get('delete_trailer') === 'delete') document.getElementById('movie_' + params.get('movieItemID')).remove();
            }
        } else if (!/\/(movieuploadcompletecloud|converttrailer)\/102$/.test(path)) throw Error('Unreviewed fixture request: ' + path);
        callbacks.done?.(response);
        for (const [key, handlers] of Object.entries(getEvents(document))) {
            if (key.startsWith('ajaxComplete')) for (const {handler} of handlers) handler({}, {status:200,responseJSON:response}, options);
        }
    },1);
    return {done(fn){callbacks.done=fn;return this;},fail(fn){callbacks.fail=fn;return this;}};
};
document.querySelector('[name="app[movie][language]"]').value = 'english';
RegisterMovieDragDrop();
