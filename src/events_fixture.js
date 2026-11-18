// Synthetic event draft editor. Native save transport is simulated, never sent.
const p=arguments[0];
window.__eventFixture=true;
window.holdEventEditorRender=false;
delete window.flushEventEditorRender;
delete window.__steamprojectEventSave;
window.On={k_EEventStateUnpublished:0,k_EEventStateStaged:1,k_EEventStateVisible:2,k_EEventStateUnlisted:3};
const nativeMethod=(name,source)=>(0,eval)('({'+source+'})')[name];
const raw={appid:42,GID:'123',type:13,clanSteamID:'synthetic',name:new Map([[0,'Existing title'],[2,'French title']]),description:new Map([[0,'[p]Existing body[/p]'],[2,'[p]French body[/p]']]),jsondata:{localized_subtitle:Array(32).fill(null),localized_summary:Array(32).fill(null),localized_title_image:['header.png'],localized_capsule_image:['capsule.png'],library_spotlight:false,unrelated:'preserved'},vecTags:['hide_store'],m_nBuildID:100,m_strBuildBranch:'',visibility_state:0,loadedAllLanguages:true,startTime:0,endTime:0,visibilityStartTime:0};
raw.GetSubTitle=i=>raw.jsondata.localized_subtitle[i];raw.GetSummary=i=>raw.jsondata.localized_summary[i];raw.BHasTag=tag=>raw.vecTags.includes(tag);
const m={m_curModel:raw,m_originalEvent:raw,m_bChanged:false,visibilitySetting:0,SetDirty(){this.m_bChanged=true;},SetEnglishTextChanged(){},BIsAllowedOnLibraryOverview(){return true;},BIsAllowedOnLibraryDetail(){return true;},BIsAllowedOnStore(){return true;},BIsAllowedInNotifications(){return true;},AddTag(tag){if(!raw.vecTags.includes(tag)){raw.vecTags.push(tag);this.SetDirty();}},ClearTags(tags){raw.vecTags=raw.vecTags.filter(t=>!tags.includes(t));this.SetDirty();}};
const s={m_editModel:m};
for(const [key,source] of Object.entries(p.sources)){const [owner,name]=key.split('.');(owner==='store'?s:m)[name]=nativeMethod(name,source);}
window.g_PartnerEventEditStore=s;window.eventSaveCalls=0;window.eventPublishCalls=0;
document.body.innerHTML='<select><option value="0">English</option><option value="2">French</option><option value="1">German</option></select><div class="AYShSUpazpQ-" role="button">Description</div><div class="AYShSUpazpQ-" role="button">Publish</div><button type="button" class="r-oWN5-ZWBY-">Save</button><button type="button" id="forbiddenPublish">Publish</button>';
document.querySelector('#forbiddenPublish').onclick=()=>{window.eventPublishCalls++;throw Error('Forbidden publication invoked');};
document.querySelector(p.save).onclick=async()=>{await s.SaveModel(m.GetClanSteamID());document.querySelector(p.save).textContent='Saved';};
document.body.insertAdjacentHTML('beforeend','<label><input type="checkbox" checked>Use visual editor</label><div contenteditable="true" class="ProseMirror"></div>');
const visualToggle=document.querySelector(p.visual_toggle);
const a=visual=>{
    const render=()=>{
    document.querySelector('.ProseMirror,textarea.eventBody')?.remove();
    const editor=document.createElement(visual?'div':'textarea');
    if(visual){editor.className='ProseMirror';editor.contentEditable='true';editor.textContent=m.GetDescription(0);}
    else{editor.className='eventBody';editor.value=m.GetDescription(0);}
    document.body.append(editor);
    };
    if(window.holdEventEditorRender)window.flushEventEditorRender=render;
    else render();
};
visualToggle.__reactPropsFixture={onChange:eval('('+p.visual_toggle_handler+')')};
visualToggle.onchange=visualToggle.__reactPropsFixture.onChange;
a(true);
[...document.querySelectorAll(p.tabs)].find(e=>e.textContent==='Publish').onclick=()=>{document.body.insertAdjacentHTML('beforeend','<label>Event URL when publicly visible:<input readonly value="https://store.steampowered.com/news/app/42/view/'+raw.GID+'"></label>');};
