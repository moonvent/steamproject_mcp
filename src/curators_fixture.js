// Synthetic native controls and transport. No Steam request or real curator data.
const p=arguments[0], kind=arguments[1] || 'search';
window.__steamprojectCuratorFixture=true;
window.fixtureCuratorPath='/curators/'+kind+'/42';
window.fixtureCuratorOffers=window.fixtureCuratorOffers || [];
window.fixtureCuratorPosts=window.fixtureCuratorPosts || [];
window.fixtureCuratorFailure=false;
window.g_unMaxTags=3;window.g_sessionID='fixtureSensitive';window.__steamprojectCuratorSubmitError=null;
window.g_ajaxInFlight=null;window.g_rgCurrentParameters=null;window.g_rgQueuedParameters=null;
window.onbeforeunload=null;
const escape=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
window.V_EscapeHTML=escape;
const head=`<div id="landingWelcome"><div class="adminSection">Curator Connect</div><div class="appName">Example (42)</div><span id="copies_sent" data-quantity="${fixtureCuratorOffers.length}">${fixtureCuratorOffers.length}</span><span id="copies_available" data-quantity="${100-fixtureCuratorOffers.length}">${100-fixtureCuratorOffers.length}</span></div>`;
const offerRow=r=>`<div class="tr" id="clan_offer_${r.curator_id}"><div class="td curator_title_td"><a href="https://store.steampowered.com/curator/${r.curator_id}-Example/"><span>${escape(r.expected_name)}</span></a></div><div class="td"><span id="offer_quant_${r.curator_id}" data-quantity="${r.copies}">${r.copies}</span><span class="date_offered">1 Jan</span></div><div class="td">${r.remaining??r.copies}</div><div class="td">${escape(r.status||'')}</div><div class="td"></div></div>`;
if(kind==='manage') {
    document.body.innerHTML=`<div class="AdminPageContent curator_connect">${head}<a href="https://partner.steamgames.com/curators/search/42">Connect with more Curators</a><div class="curator_table" id="curator_active_table"><div class="header_row"><div>Curator</div><div>Offered</div><div>Remaining</div><div>Status</div><div></div></div>${fixtureCuratorOffers.map(offerRow).join('')}</div></div>`;
    return;
}
const languages=p.languages.map(o=>{const i=o.indexOf(':');return `<option value="${escape(o.slice(0,i))}">${escape(o.slice(i+1))}</option>`;}).join('');
document.body.innerHTML=`<div class="AdminPageContent curator_connect">${head}<form id="advsearchform" method="GET" action="https://partner.steamgames.com/curators/search/" onsubmit="AjaxSearch(); return false;"><input type="text" id="displayform_term" maxlength="64"><div id="tags_preferred"></div><div id="app_tag_form"></div><a id="advanced_search_expander"></a><div id="advanced_search_ctn" style="display:none"><select id="displayform_language">${languages}</select>${['os_windows','os_mac','os_linux','content_vr'].map(k=>`<input type="checkbox" id="${k}" name="${k}">`).join('')}</div></form><div id="search_results"></div><form id="curatorsendform" method="POST" action="https://partner.steamgames.com/curators/send/42"><input type="hidden" name="sessionid" value="fixtureSensitive"><div class="section_content"><div id="curator_offer"><div id="curator_offer_header" style="display:none"><div id="curator_offer"></div></div></div></div><div class="no_offers">No selection</div><textarea name="curator_message" maxlength="1800"></textarea><div id="submit_section" style="display:none"><button type="submit" id="send_button">Send</button></div></form></div>`;
window.fixtureCuratorCatalog=[{curator_id:'101',name:'Example Reviewer',tags:['Action']},{curator_id:'102',name:'Another Reviewer',tags:['Arcade']}];
window.g_rgGlobalPopularTags=[{tagid:19,name:'Action'},{tagid:1773,name:'Arcade'}];
const card=r=>{
    const href='https://store.steampowered.com/curator/'+r.curator_id+'-Example/';
    const handler=`AddCurator( ${r.curator_id}, ${JSON.stringify(r.name)}, '${href}' );`;
    return `<div class="curator_search_table"><a class="curator_name" data-clanid="${r.curator_id}" href="${href}">${escape(r.name)}</a><a class="steam_curator_row" data-clanid="${r.curator_id}" href="${href}"></a><div class="curator_status">reviews: 12 | last updated: 1 day ago</div><div class="curator_followers">100 followers</div><div class="curator_language"><span>Reviews in:</span> 0</div><p class="curator_description">Example coverage</p><div class="curator_tags">${r.tags.map(t=>`<div class="tag_preferred"><div>${escape(t)}</div></div>`).join('')}</div><a class="action_cell" id="AddCuratorBtn_${r.curator_id}" onclick="${escape(handler)}">Add to List</a></div>`;
};
const render=params=>{
    const rows=fixtureCuratorCatalog.filter(r=>r.name.toLowerCase().includes(params.term.toLowerCase()));
    // Native paging pads small numbers with spaces and still counts curators that
    // already have the game, whose cards are omitted behind a note.
    const hidden=window.fixtureCuratorHidden||[], shown=rows.filter(r=>!hidden.includes(r.curator_id));
    const note=shown.length<rows.length?'<div class="fixture_note">Curators that already have this game have been excluded from your search results.</div>':'';
    return rows.length?`${note}<span class="search_paging">Showing 1 - ${String(rows.length).padStart(2)} of ${String(rows.length).padStart(3)}</span>${shown.map(card).join('')}`:'<span class="curator_results">No results found. </span>';
};
document.querySelector('#search_results').innerHTML=render({term:''});
const hooks={};
window.$J=value=>{
    let es;
    if(typeof value!=='string')es=[value];
    else if(value.startsWith('<')){const t=document.createElement('template');t.innerHTML=value;es=[t.content.firstElementChild];}
    else if(/^#[\w]+$/.test(value)){const e=document.getElementById(value.slice(1));es=e?[e]:[];}
    else es=Array.from(document.querySelectorAll(value));
    return {length:es.length,
        each(f){es.forEach((e,i)=>f(i,e));return this;},children(){return {length:es[0].children.length};},
        text(v){if(v===undefined)return es[0]?.textContent;es.forEach(e=>e.textContent=v);return this;},
        val(){return es[0]?.value;},is(){return es[0]?.checked;},addClass(c){es.forEach(e=>e.classList.add(c));return this;},
        append(other){es.forEach(e=>other.elements.forEach(n=>e.append(n)));return this;},
        click(f){es.forEach(e=>e.addEventListener('click',f));return this;},remove(){es.forEach(e=>e.remove());return this;},
        show(){es.forEach(e=>e.style.display='');return this;},hide(){es.forEach(e=>e.style.display='none');return this;},
        html(v){es.forEach(e=>e.innerHTML=v);return this;},off(n){delete hooks[n];return this;},on(n,f){hooks[n]=f;return this;},elements:es};
};
$J.param=params=>{const u=new URLSearchParams();for(const [k,v]of Object.entries(params)){if(Array.isArray(v))v.forEach(x=>u.append(k+'[]',x));else u.append(k,String(v));}return u.toString();};
Object.toQueryString=$J.param;
$J.ajax=options=>{
    if(options.type!=='GET'||options.url!=='https://partner.steamgames.com/curators/search/42/results')throw Error('Unexpected fixture transport');
    let always;
    const serialized=$J.param(options.data), success=!fixtureCuratorFailure;
    setTimeout(()=>{
        if(success)options.success(render(options.data));
        if(always)always();
        Object.values(hooks).forEach(f=>f({}, {status:success?200:500}, {...options,url:options.url+'?'+serialized,data:undefined}));
    },5);
    return {always(f){always=f;return this;}};
};
for(const [name,source]of Object.entries(p.sources))window[name]=(0,eval)('('+source.replaceAll('{app}','42')+')');
document.querySelector('#curatorsendform').addEventListener('submit',e=>{
    // A fixture cannot navigate or send a real form, even if validation rejects it.
    e.preventDefault();
    if(window.__steamprojectCuratorSubmitError)return;
    const data=Object.fromEntries(new FormData(e.target));
    if(data.sessionid!=='fixtureSensitive')throw Error('Native binding changed');
    delete data.sessionid;
    fixtureCuratorPosts.push(data);
    for(const row of document.querySelectorAll('#curatorsendform .row')) {
        const id=row.id.slice('curator_offer_'.length);
        fixtureCuratorOffers.push({curator_id:id,expected_name:row.querySelector('a').textContent,copies:Number(row.querySelector('select').value)});
    }
});
