// Reviewed Curator Connect controls. Never activates, expires or changes offers.
const [p, app, mode, value] = arguments;
const fail = text => { throw Error('Curator Connect template mismatch: ' + text); };
const one = (root, selector) => {
    const es = root.querySelectorAll(selector);
    if (es.length !== 1) fail('missing or ambiguous ' + selector);
    return es[0];
};
const path = kind => p[kind + '_path'].replace('{app}', String(app));
const fixture = location.protocol === 'data:' && window.__steamprojectCuratorFixture === true;
const url = new URL(fixture ? p.origin + window.fixtureCuratorPath : location.href);
if (url.origin !== p.origin || url.search || url.hash || document.querySelector('input[type=password]')) fail('origin or authentication');
const kind = url.pathname === path('manage') ? 'manage' : url.pathname === path('search') ? 'search' : null;
if (!kind) fail('page or AppID');
const root = one(document, p.root);
if (!one(root, p.identity).textContent.trim().endsWith('(' + app + ')')
    || one(root, p.heading).textContent.trim() !== p.heading_text) fail('app identity');
const integer = text => {
    if (!/^\d+$/.test(String(text))) fail('integer');
    const n = Number(text);
    if (!Number.isSafeInteger(n)) fail('unsafe integer');
    return n;
};
const quantity = selector => {
    const e = one(root, selector), n = integer(e.textContent.trim());
    if (integer(e.dataset.quantity) !== n) fail('quantity binding');
    return n;
};
const counters = {offers_sent: quantity(p.offers_sent), offers_available: quantity(p.offers_available)};
if (counters.offers_sent + counters.offers_available !== p.max_offers) fail('offer limits');
const link = (e, id) => {
    const u = new URL(e.href);
    if (u.origin !== 'https://store.steampowered.com' || !new RegExp('^/curator/' + id + '(?:-|/)').test(u.pathname) || u.search || u.hash) fail('curator link ' + JSON.stringify(u.origin + u.pathname + u.search));
    return u.href;
};
if (kind === 'manage') {
    if (mode !== 'read' && mode !== 'identity') fail('management is read-only');
    const table = one(root, p.offers_table);
    if (root.querySelectorAll('.curator_table').length !== 1) fail('unreviewed history table');
    const headings = Array.from(one(table, '.header_row').children, e => e.textContent.trim());
    if (JSON.stringify(headings) !== JSON.stringify(['Curator','Offered','Remaining','Status',''])) fail('offer headings');
    const offers = Array.from(table.querySelectorAll(':scope > .tr'), row => {
        const match = /^clan_offer_([1-9]\d*)$/.exec(row.id);
        if (!match) fail('offer identity');
        const id = match[1], cells = Array.from(row.children);
        if (cells.length !== 5 || cells.some(e => !e.classList.contains('td'))) fail('offer columns');
        const a = one(cells[0], 'a'), name = one(a, 'span').textContent.trim();
        const offered = one(cells[1], '#offer_quant_' + id);
        const copies = integer(offered.textContent.trim()), remaining = integer(cells[2].textContent.trim());
        if (!name || integer(offered.dataset.quantity) !== copies || copies < 1 || copies > p.max_copies || remaining > copies) fail('offer values');
        return {curator_id:id, name, url:link(a,id), copies_offered:copies, copies_remaining:remaining,
            copies_accepted:copies-remaining, copies_accepted_derived:true,
            date_offered_text:one(cells[1], '.date_offered').textContent.trim(),
            status_text:cells[3].textContent.trim() || null};
    });
    if (new Set(offers.map(o=>o.curator_id)).size !== offers.length || offers.length !== counters.offers_sent) fail('offer coverage');
    const a = one(root, 'a[href="' + p.origin + path('search') + '"]');
    if (a.textContent.trim() !== p.search_link_text) fail('search link');
    return {app_id:app,...counters,offers,scope:'Offers rendered by the native management page; message and recipient player identities are unavailable'};
}
const normalize = s => s.replace(/[ \t]+$/gm,'').trim();
for (const [name, source] of Object.entries(p.sources)) {
    if (typeof window[name] !== 'function' || normalize(window[name].toString()) !== normalize(source.replaceAll('{app}',String(app)))) fail('native handler ' + name);
}
const search = one(root,p.search_form), form = one(root,p.offer_form), offerList = one(root,p.offer_list);
if (search.tagName !== 'FORM' || search.method.toUpperCase() !== 'GET'
    || search.action !== p.origin + '/curators/search/' || search.getAttribute('onsubmit') !== 'AjaxSearch(); return false;') fail('search form');
if (form.tagName !== 'FORM' || form.method.toUpperCase() !== 'POST' || form.action !== p.origin + path('send') || form.target || form.enctype !== 'application/x-www-form-urlencoded') fail('send destination');
const secret = one(form,'input[name=sessionid]');
if (secret.type !== 'hidden' || secret.form !== form || !secret.value || secret.value !== window.g_sessionID) fail('native session binding');
const term = one(search,p.term), language = one(search,p.language), tags = one(search,p.tags);
const message = one(form,p.message), send = one(form,p.send_button);
if (term.tagName !== 'INPUT' || term.type !== 'text' || term.maxLength !== p.term_maxlength || term.disabled || term.readOnly
    || language.tagName !== 'SELECT' || language.type !== 'select-one' || language.disabled
    || JSON.stringify(Array.from(language.options,o=>o.value+':'+o.text.trim())) !== JSON.stringify(p.languages)
    || message.tagName !== 'TEXTAREA' || message.maxLength !== p.message_maxlength || message.disabled || message.readOnly || message.form !== form
    || send.tagName !== 'BUTTON' || send.type !== 'submit' || send.form !== form || send.disabled || send.textContent.trim() !== 'Send' || ['formaction','formmethod','formtarget','formenctype','onclick'].some(k=>send.hasAttribute(k))) fail('form controls');
const checks = {};
for (const key of ['os_windows','os_mac','os_linux','content_vr']) {
    const e=one(search,'#'+key);
    if(e.tagName !== 'INPUT' || e.type !== 'checkbox' || e.name !== key || e.disabled) fail('filter '+key);
    checks[key]=e;
}
const catalog = window.g_rgGlobalPopularTags;
if (window.g_unMaxTags !== 3 || !Array.isArray(catalog) || !catalog.length || catalog.some(t=>!Number.isSafeInteger(t.tagid)||typeof t.name!=='string')) fail('tag catalog');
const filters = page => ({term:term.value,language:language.value,tags:Array.from(tags.querySelectorAll(':scope > .tag_preferred'),e=>e.textContent.trim()),
    os:['windows','mac','linux'].filter(k=>checks['os_'+k].checked),vr_only:checks.content_vr.checked,page});
const selected = () => Array.from(offerList.querySelectorAll(':scope > .row'),row=>{
    const m=/^curator_offer_([1-9]\d*)$/.exec(row.id);
    if(!m) fail('selected identity');
    const id=m[1], hidden=one(row,'input[name=curator_id_'+id+']'), q=one(row,'select[name=curator_quantity_'+id+']'), a=one(row,'.curator_offer_name a');
    if(hidden.type!=='hidden'||hidden.value!==id||hidden.form!==form||q.form!==form||q.disabled
        ||JSON.stringify(Array.from(q.options,o=>o.value+':'+o.text))!==JSON.stringify(['1:1','2:2','3:3','4:4','5:5'])) fail('selected controls');
    return {curator_id:id,expected_name:a.textContent.trim(),copies:integer(q.value),url:link(a,id)};
});
const current = selected();
if(new Set(current.map(r=>r.curator_id)).size!==current.length || form.elements.length!==3+current.length*2) fail('unexpected send controls');
const busy = !!window.g_ajaxInFlight || !!window.g_rgQueuedParameters;
if (mode === 'identity') return {app_id:app,kind};
if (mode === 'ready') return {ready:!busy,search_ack:window.__steamprojectCuratorSearchAck || null};
if (mode === 'unsaved') return {pending:current.length>0 || message.value.length>0};
// List and message only, so an unreadable results page can still be searched away from.
if (mode === 'selection') return {selected:current,message:message.value};
if (busy) fail('search is still loading');
const results = one(root,p.results);
const read = () => {
    const cards=Array.from(results.querySelectorAll(p.result_rows));
    const empty=results.querySelectorAll('span.curator_results');
    let page=1, first=0, last=0,total=0,hidden=0;
    if(empty.length) {
        if(empty.length!==1 || empty[0].textContent.trim()!=='No results found.' || cards.length) fail('empty search marker');
    } else {
        const paging=one(results,'.search_paging').textContent.trim();
        // Steam pads small numbers with spaces, e.g. "Showing 1 -  1 of   1".
        const m=/^Showing +([\d,]+) +- +([\d,]+) +of +([\d,]+)$/.exec(paging);
        if(!m) fail('pagination');
        [first,last,total]=m.slice(1).map(s=>integer(s.replaceAll(',','')));
        page=Math.floor((first-1)/30)+1;
        // Steam counts curators that already have the game in the range but omits their
        // cards, announcing it with an exact note outside the cards.
        const NOTE='Curators that already have this game have been excluded from your search results.';
        const notes=Array.from(results.querySelectorAll('*')).filter(e=>e.textContent.replace(/\s+/g,' ').trim()===NOTE
            && !Array.from(e.children).some(c=>c.textContent.replace(/\s+/g,' ').trim()===NOTE) && !cards.some(c=>c.contains(e)));
        if(notes.length>1) fail('excluded curators note');
        const span=last-first+1;
        if(first<1 || last<first || total<last || span>30 || cards.length>span || (cards.length<span && !notes.length)) fail('result coverage');
        hidden=span-cards.length;
    }
    const curators=cards.map(card=>{
        const a=one(card,'a.curator_name'),id=a.dataset.clanid;
        if(!/^[1-9]\d*$/.test(id)) fail('result curator ID');
        const avatar=one(card,'a.steam_curator_row');
        if(avatar.dataset.clanid!==id || link(avatar,id)!==link(a,id)) fail('result identity binding');
        const action=one(card,'a.action_cell');
        const name=a.textContent.trim(),href=link(a,id);
        // Parse the reviewed native argument grammar without evaluating JavaScript.
        const m=/^AddCurator\( ([1-9]\d*), ("(?:[^"\\]|\\.)*"), '(https:\/\/store\.steampowered\.com\/curator\/[^']*)' \);$/.exec(action.getAttribute('onclick')||'');
        if(!m||m[1]!==id||JSON.parse(m[2])!==name||m[3]!==href||action.id!=='AddCuratorBtn_'+id||action.textContent.trim()!=='Add to List') fail('Add to List control');
        return {curator_id:id,name,url:href,description:one(card,'.curator_description').textContent.trim(),
            followers_text:one(card,'.curator_followers').textContent.trim(),reviews_and_updated_text:one(card,'.curator_status').textContent.trim(),
            review_language_text:Array.from(one(card,'.curator_language').childNodes).filter(n=>n.nodeType===Node.TEXT_NODE).map(n=>n.textContent).join('').trim(),
            tags:Array.from(card.querySelectorAll('.curator_tags .tag_preferred'),e=>e.textContent.trim())};
    });
    if(new Set(curators.map(r=>r.curator_id)).size!==curators.length)fail('duplicate search results');
    return {app_id:app,...counters,filters:filters(page),pagination:{page,first,last,total,page_size:30,hidden_existing_offers:hidden},curators,
        languages:p.languages,tag_catalog:catalog,advanced_filters_visible:!!one(search,p.advanced).getClientRects().length,
        selected:current,message:message.value};
};
if(mode==='read')return read();
if(mode==='query') {
    // A list may be kept only on explicit request; the caller verifies it afterwards.
    const preserve=value && value.preserve_selection===true;
    if(message.value || (current.length && !preserve)) fail('unsaved curator selection or message');
    const q=preserve?value.query:value;
    if(!q || typeof q.term!=='string' || q.term.length>term.maxLength || !Array.from(language.options).some(o=>o.value===q.language)
        || !Array.isArray(q.tags)||q.tags.length>3||new Set(q.tags).size!==q.tags.length||q.tags.some(t=>!catalog.some(c=>c.name===t))
        || !Array.isArray(q.os)||new Set(q.os).size!==q.os.length||q.os.some(o=>!['windows','mac','linux'].includes(o))
        || typeof q.vr_only!=='boolean'||!Number.isSafeInteger(q.page)||q.page<1) fail('query');
    window.ToggleAdvancedSearch(true);
    term.value=q.term; language.value=q.language;
    for(const k of ['windows','mac','linux'])checks['os_'+k].checked=q.os.includes(k);
    checks.content_vr.checked=q.vr_only;
    tags.replaceChildren();
    // AddTag dispatches native GET searches; the last complete filter set is queued.
    for(const tag of q.tags)window.AddTag(window.$J(tags),tag);
    window.__steamprojectCuratorSearchAck=null;
    window.$J(document).off('ajaxComplete.steamprojectCurator').on('ajaxComplete.steamprojectCurator',(event,xhr,options)=>{
        const u=new URL(options.url,location.href);
        if(u.origin===p.origin && u.pathname===path('search')+'/results' && options.type.toUpperCase()==='GET')
            window.__steamprojectCuratorSearchAck={status:xhr.status,parameters:new URLSearchParams(options.data ?? u.search).toString(),expected:new URLSearchParams(window.$J.param(window.g_rgCurrentParameters)).toString()};
    });
    window.g_rgCurrentParameters=null;
    window.AjaxSearch(q.page);
    return {requested:q};
}
if(mode==='add') {
    const r=value;
    if(!/^[1-9]\d*$/.test(r.curator_id)||!r.expected_name||link({href:r.url},r.curator_id)!==r.url||current.some(c=>c.curator_id===r.curator_id))fail('recipient lookup');
    if(!Number.isSafeInteger(r.copies)||r.copies<1||r.copies>p.max_copies)fail('copies');
    window.AddCurator(Number(r.curator_id),r.expected_name,r.url);
    const row=one(offerList,'#curator_offer_'+r.curator_id),q=one(row,'select');
    q.value=String(r.copies);q.dispatchEvent(new Event('change',{bubbles:true}));
    return {selected:selected()};
}
if(mode==='quantity') {
    const id=String(value.curator_id);
    if(!/^[1-9]\d*$/.test(id)||!current.some(c=>c.curator_id===id))fail('list row');
    if(!Number.isSafeInteger(value.copies)||value.copies<1||value.copies>p.max_copies)fail('copies');
    const q=one(one(offerList,'#curator_offer_'+id),'select[name=curator_quantity_'+id+']');
    q.value=String(value.copies);q.dispatchEvent(new Event('change',{bubbles:true}));
    if(q.value!==String(value.copies))fail('quantity readback');
    return {selected:selected()};
}
if(mode==='remove') {
    const id=String(value.curator_id);
    if(!/^[1-9]\d*$/.test(id)||!current.some(c=>c.curator_id===id))fail('list row');
    // The row's own delete icon must call the reviewed native handler for this row.
    const icon=one(one(offerList,'#curator_offer_'+id),'a.icon_delete');
    if(icon.getAttribute('onclick')!=='RemoveCurator('+id+'); return false;')fail('delete control');
    window.RemoveCurator(Number(id));
    if(selected().some(c=>c.curator_id===id))fail('removal readback');
    return {selected:selected()};
}
if(mode==='recover') {
    const expected=value.recipients;
    if(current.length>expected.length || current.some((r,i)=>r.curator_id!==expected[i].curator_id||r.expected_name!==expected[i].expected_name||r.copies!==expected[i].copies)
        || (message.value!=='' && message.value!==value.message))fail('unrelated manual input during recovery');
    for(const r of current)window.RemoveCurator(Number(r.curator_id));
    message.value='';message.dispatchEvent(new Event('input',{bubbles:true}));
    if(selected().length || message.value)fail('local form recovery');
    return {local_form_cleared:true};
}
if(mode==='fill') {
    if(message.value)fail('existing message');
    message.value=value.message;message.dispatchEvent(new Event('input',{bubbles:true}));
    if(message.value!==value.message)fail('message readback');
    return {selected:selected(),message:message.value};
}
if(mode==='verify'||mode==='arm') {
    const verify=()=>{
        if((!fixture&&(location.origin!==p.origin||location.pathname!==path('search')||location.search||location.hash))||form.action!==p.origin+path('send')||form.method.toUpperCase()!=='POST')fail('submission destination');
        if(one(form,p.send_button)!==send||send.disabled||send.form!==form||['formaction','formmethod','formtarget','formenctype','onclick'].some(k=>send.hasAttribute(k))||form.target||form.enctype!=='application/x-www-form-urlencoded')fail('submission control changed');
        const actual=selected().map(({curator_id,expected_name,copies})=>({curator_id,expected_name,copies}));
        const expected=value.recipients.map(({curator_id,expected_name,copies})=>({curator_id,expected_name,copies}));
        if(JSON.stringify(actual)!==JSON.stringify(expected)||message.value!==value.message||form.elements.length!==3+actual.length*2)fail('submission content');
    };
    verify();
    if(mode==='arm')form.addEventListener('submit',event=>{try{verify();}catch(e){event.preventDefault();event.stopImmediatePropagation();window.__steamprojectCuratorSubmitError=String(e);}}, {capture:true,once:true});
    return {selected:selected(),message:message.value,sent:false};
}
fail('unsupported action');
