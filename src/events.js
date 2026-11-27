// Reviewed Steam Community event editor. Never invokes publication controls.
const [p, app, mode, definition] = arguments;
const fail = s => { throw Error(s); };
const fixture = location.protocol === 'data:' && window.__eventFixture === true;
const prefix = p.path.replace('{app}', String(app));
if (!fixture && (location.origin !== p.origin || !location.pathname.startsWith(prefix) ||
    !/^\d*$/.test(location.pathname.slice(prefix.length)) || location.hash ||
    [...new URLSearchParams(location.search).keys()].some(k=>k!=='tab'))) fail('Wrong event editor or AppID');
if (document.querySelector('input[type=password]')) fail('Authentication required');
const s = window.g_PartnerEventEditStore;
if (!s || typeof s.GetEditModel !== 'function') fail('Event editor not loaded');
const m = s.GetEditModel();
if (!m || m.GetAppID() !== app || !p.editable_event_types.includes(m.GetEventType())) fail('Expected active app Regular Update or Game Release editor');
if (!fixture && location.pathname.slice(prefix.length) !== m.GetGID()) fail('Event ID mismatch');
for (const [key,source] of Object.entries(p.sources)) {
    const [owner,name]=key.split('.');
    const object=owner==='store'?s:m;
    if (typeof object[name] !== 'function' || object[name].toString() !== source) fail('Changed native event method: '+key);
}
const langs=[...document.querySelectorAll(p.language_selector)].filter(e=>e.getClientRects().length);
if (!langs.length || langs.some(e=>e.type!=='select-one')) fail('Missing language control');
const languageIDs=new Set(langs[0].options.length?[...langs[0].options].filter(o=>!o.disabled).map(o=>o.value):[]);
if (!languageIDs.has('0') || [...languageIDs].some(id=>!Object.hasOwn(p.languages,id))) fail('Changed event language catalog');
if (langs.some(e=>JSON.stringify([...e.options].filter(o=>!o.disabled).map(o=>o.value))!==JSON.stringify([...languageIDs]))) fail('Inconsistent language controls');
function state() {
    const raw=m.GetEventModel();
    if (raw.loadedAllLanguages!==true || !raw.jsondata || !Array.isArray(raw.vecTags)) fail('Incomplete event localization/model');
    const languages={};
    for (const [id,code] of Object.entries(p.languages)) languages[code]={event_title:m.GetName(+id)||'',event_subtitle:m.GetSubTitle(+id)||'',event_summary:m.GetSummary(+id)||'',event_body:m.GetDescription(+id)||''};
    return {app_id:app,event_id:m.GetGID(),event_type:m.GetEventType(),dirty:m.BIsDirty(),hidden:m.BHidden(),published:m.BPublished(),unlisted:m.BUnlisted(),
        languages,available_languages:[...languageIDs].map(id=>p.languages[id]),
        visibility:{store:m.BWillShowOnStoreDueToSettings(),library_overview:m.BWillShowOnLibraryOverviewDueToSettings(),library_detail:m.BWillShowOnLibraryDetailDueToSettings(),spotlight:raw.jsondata.library_spotlight===true},
        jsondata:JSON.parse(JSON.stringify(raw.jsondata)),tags:[...raw.vecTags],build_id:raw.m_nBuildID,build_branch:raw.m_strBuildBranch,
        start_time:raw.startTime,end_time:raw.endTime,visibility_start:raw.visibilityStartTime,visibility_end:raw.visibilityEndTime??null,
        artwork:JSON.parse(JSON.stringify({header:raw.jsondata.localized_title_image??null,capsule:raw.jsondata.localized_capsule_image??null})),
        publication_performed:false};
}
if (mode==='read') return state();
if (mode==='plain-editor' || mode==='visual-editor' || mode==='editor-state') {
    const toggles=[...document.querySelectorAll(p.visual_toggle)].filter(e=>e.getClientRects().length && e.parentElement.textContent.trim()===p.visual_toggle_label);
    if(toggles.length!==1 || toggles[0].type!=='checkbox' || toggles[0].disabled) fail('Changed visual editor toggle');
    const e=toggles[0], keys=Object.keys(e).filter(key=>key.startsWith('__reactProps'));
    if(keys.length!==1 || typeof e[keys[0]].onChange!=='function' || e[keys[0]].onChange.toString()!==p.visual_toggle_handler) fail('Changed visual editor toggle handler');
    if(mode==='editor-state') {
        const editors=[...document.querySelectorAll(p.visual_editor)].filter(editor=>editor.getClientRects().length);
        if(editors.length>1)fail('Ambiguous visual event editor');
        return {visual:e.checked,ready:e.checked?editors.length===1:editors.length===0};
    }
    const desired=mode==='visual-editor', clicked=e.checked!==desired;
    if(clicked)e.click();
    return {visual:desired,clicked};
}
function tab(name) {
    const es=[...document.querySelectorAll(p.tabs)].filter(e=>e.textContent.replace(/^(Complete|Incomplete) \d+\/\d+/,'')===name);
    if(es.length!==1||es[0].getAttribute('role')!=='button') fail('Ambiguous event tab: '+name);
    es[0].click();return {tab:name};
}
if(mode==='publish-tab') return tab('Publish'); // Navigation only, never the Publish button.
if(mode==='description-tab') return tab('Description');
if(mode==='url') {
    const es=[...document.querySelectorAll(p.public_url)].filter(e=>e.getClientRects().length);
    if(es.length!==1||es[0].type!=='text'||!es[0].readOnly||!document.body.innerText.includes(p.public_url_label)) fail('Missing public event URL field');
    const url=new URL(es[0].value);
    if(url.origin!=='https://store.steampowered.com'||url.pathname!==`/news/app/${app}/view/${m.GetGID()}`||url.search||url.hash) fail('Wrong public event URL');
    return {event_id:m.GetGID(),event_url:url.href,publicly_visible:m.BPublished()&&!m.BHidden()&&!m.BUnlisted(),publication_performed:false};
}
if(mode==='fill') {
    if(m.BPublished()||m.BUnlisted()||!m.BHidden()) fail('Only unpublished event drafts may be edited');
    const before=state();
    for(const [code,text] of Object.entries(definition.languages)) {
        if(!before.available_languages.includes(code)) fail('Language not in editor: '+code);
        const id=+Object.keys(p.languages).find(id=>p.languages[id]===code);
        m.SetName(id,text.event_title);m.SetSubTitle(id,text.event_subtitle);m.SetSummary(id,text.event_summary);m.SetDescription(id,text.event_body);
    }
    if(definition.visibility) {
        const v=definition.visibility;
        for(const [field,tag] of Object.entries(p.hide_tags)) m.SetTag(tag,!v[field]);
        m.SetLibrarySpotlight(v.spotlight);
    }
    const filled=state();
    for(const [code,text] of Object.entries(definition.languages)) for(const [key,value] of Object.entries(text)) if(filled.languages[code][key]!==value) fail('Event text readback mismatch: '+code+'/'+key);
    if(definition.visibility) for(const [key,value] of Object.entries(definition.visibility)) if(filled.visibility[key]!==value) fail('Requested location blocked or unsupported: '+key);
    return filled;
}
if(mode==='observe') {
    if(window.__steamprojectEventSave) fail('Event save observer already installed');
    const native=s.SaveModel;
    const action=s.InternalSaveAction;
    s.InternalSaveAction=function(...args){if(args[1]!==false) fail('Publication prohibited');return action.apply(this,args);};
    s.SaveModel=async function(...args){
        try {const r=await native.apply(this,args);window.__steamprojectEventSave={ok:r.success===1,success:r.success,gid:String(r.gid||m.GetGID())};return r;}
        catch(error){window.__steamprojectEventSave={ok:false,error:'Native draft Save failed'};throw error;}
        finally {s.SaveModel=native;s.InternalSaveAction=action;}
    };
    const buttons=[...document.querySelectorAll(p.save)].filter(e=>e.getClientRects().length&&e.textContent.trim()==='Save');
    if(buttons.length!==1||buttons[0].type!=='button'||buttons[0].disabled) fail('Draft Save changed');
    buttons[0].click();return {observing:true,clicked:true};
}
if(mode==='save-control') {
    const es=[...document.querySelectorAll(p.save)].filter(e=>e.getClientRects().length&&e.textContent.trim()==='Save');
    if(es.length!==1||es[0].type!=='button'||es[0].disabled) fail('Expected unique native draft Save button');
    return true;
}
fail('Unsupported event operation');
