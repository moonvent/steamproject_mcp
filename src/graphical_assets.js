const [p, page, app, action, payload] = arguments;
const fail = s => { throw Error('Graphical assets template mismatch: ' + s); };
const one = (selector, root=document) => { const a=root.querySelectorAll(selector); if(a.length!==1)fail(selector);return a[0]; };
const root=one(p.root);
for(const [name,source] of Object.entries(p.sources))
    if(typeof window[name]!=='function'||window[name].toString().replace(/\r\n/g,'\n')!==source.replace(/\r\n/g,'\n'))fail('handler '+name);
if(JSON.stringify(g_ImageTypes)!==JSON.stringify(JSON.parse(p.types_json))) {
    const canonical=v=>JSON.stringify(v, Object.keys(v).sort());
    const expected=JSON.parse(p.types_json);
    if(g_ImageTypes.length!==expected.length||g_ImageTypes.some((v,i)=>canonical(v)!==canonical(expected[i])))fail('image definitions');
}
const props=JSON.parse(one('[data-featuretarget="storeadmin-graphicalassets-confirmdialog"]',root).dataset.props);
if(props.apptype!=='Game'||props.altasset!==''||props.altpostfix!==''||!/^[0-9]+$/.test(props.itemid))fail('base upload identity');
const fixture=location.protocol==='data:'&&window.__graphicalAssetsFixture===true;
if(window.g_AppId!==app||document.querySelector('input[type=password]'))fail('AppID or authentication');
if(!fixture&&(location.origin!==page.origin||location.pathname.replace(/\/$/,'')!==page.path_prefix+props.itemid))fail('editor origin or item ID');
const form=one(page.form_selector);
const destination=new URL(form.getAttribute('action'),fixture?page.origin:location.href);
if(form.tagName!=='FORM'||destination.origin!==page.origin||destination.pathname!==page.save_path_prefix+props.itemid)fail('Save destination');
const button=one(p.upload,root);
if(button.getAttribute('onclick')!==`SubmitImageUpload( ${props.itemid}, 'Game', '', '', 0 );`)fail('upload button');
if(!new URL(location.href).searchParams.has('base_assets')||one(p.base,root).value!=='base'||!one(p.base,root).checked)fail('not editing base assets');
const cleanUrl=s=>{const u=new URL(s);u.searchParams.delete('t');return u.href;};
const previews=()=>[...one(p.preview,root).querySelectorAll('div.screenshot_upload_preview')];
if(action==='cancel') {
    const dialogs=[...document.querySelectorAll(p.dialog)];
    if(dialogs.length){if(dialogs.length!==1)fail('ambiguous dialog');const d=dialogs[0];if(one('[role=heading]',d).textContent!==p.dialog_title)fail('cancel title');const b=one('button[type=button]',d);if(b.textContent.trim()!==p.cancel_text)fail('cancel button');b.click();}
    return {canceled:true};
}
if(action==='read') {
    const slots={};
    for(const [slot,s] of Object.entries(p.slots)) {
        const e=one(s.selector,root), section=e.closest('.image_type_section')||e.closest('.section');
        if(e.tagName!=='IMG')fail('preview image');
        const links=[...section.querySelectorAll('a[onclick^="SetImageSrc("]')].map(a=>{
            const h=a.getAttribute('onclick'), m=h.match(/,\s*("(?:[^"\\]|\\.)*")\); return false;$/);
            if(!m)fail('localized preview handler');
            return {language:a.textContent.trim(),url:cleanUrl(JSON.parse(m[1]))};
        });
        if(slot!=='page_background' && (links.filter(v=>v.language==='English').length!==1 || links.find(v=>v.language==='English').url!==cleanUrl(e.src)))fail('English preview identity');
        slots[slot]={url:cleanUrl(e.src),links};
    }
    return {item_id:props.itemid,slots,screenshots:[...one('#screenshot_container',root).querySelectorAll('.screenshot_thumb')].map(e=>({id:e.id,images:[...e.querySelectorAll('a')].map(a=>(a.getAttribute('onclick')||a.getAttribute('href')||'').replace(/\?t=\d+/g,'')),settings:[...e.querySelectorAll('input,select')].map(v=>({name:v.name,value:v.value}))}))};
}
if(action==='prepare') {
    if(previews().length)fail('existing pending previews');
    const agreement=root.querySelector('.graphical_assets_base_assets_drop_warning_btn');
    if(agreement&&agreement.getClientRects().length) {
        if(agreement.textContent.trim()!=='Agree and continue'||agreement.getAttribute('onclick')!=='AgreeToBaseAssetsUpload();')fail('base agreement');
        agreement.click();
    }
    window.__graphicalPrepared={loaded:0,error:null};
    payload.forEach(v=>{ const img=new Image();img.onload=()=>{ OnImagesLoadComplete([{filename:v.filename,image:img}]);window.__graphicalPrepared.loaded++;};img.onerror=()=>window.__graphicalPrepared.error='Image decode failed';img.src=v.data; });
    return {preparing:payload.length};
}
if(action==='prepared') return window.__graphicalPrepared;
if(action==='configure') {
    const rows=previews();if(rows.length!==payload.length)fail('preview count');
    for(const v of payload) {
        const matches=rows.filter(e=>one('.image_file_name',e).textContent===v.filename);if(matches.length!==1)fail('preview filename');
        const e=matches[0],type=one('select.image_type_select',e),lang=one('select.image_language_select',e);
        if(type.getAttribute('onchange')!=='return OnImageSelectTypeChanged( this );'||![...type.options].some(o=>o.value===v.type))fail('image category');
        type.value=v.type;type.dispatchEvent(new Event('change',{bubbles:true}));
        if(![...lang.options].some(o=>o.value==='english'&&o.text==='English'))fail('English language');
        lang.value='english';lang.dispatchEvent(new Event('change',{bubbles:true}));
        const img=$J(one('.actual_screenshot',e)).data('image');
        if(type.value!==v.type||lang.value!=='english'||img.width!==v.width||img.height!==v.height)fail('preview readback');
    }
    return {configured:payload.length,language:'english',base_assets:true};
}
if(action==='submit') {
    const rows=previews();
    if(rows.length!==payload.length)fail('submit count');
    for(const v of payload) {
        const matches=rows.filter(e=>one('.image_file_name',e).textContent===v.filename);
        if(matches.length!==1)fail('submit filename');
        const e=matches[0], img=$J(one('.actual_screenshot',e)).data('image');
        if(one('select.image_type_select',e).value!==v.type||one('select.image_language_select',e).value!=='english'||img.src!==v.data||img.width!==v.width||img.height!==v.height)fail('submit readback');
    }
    // Observe acknowledgement without replacing the native AJAX callback or redirect.
    $J(document).ajaxComplete(function(_event,xhr,settings){
        const u=new URL(settings.url,location.href);
        if(u.origin===location.origin&&u.pathname===`/admin/game/save/${props.itemid}`) {
            sessionStorage.setItem('steamproject_graphical_ack',JSON.stringify({status:xhr.status,response:xhr.responseText}));
        }
    });
    sessionStorage.removeItem('steamproject_graphical_ack');
    button.click();return {submitted:true};
}
if(action==='confirm') {
    const d=one(p.dialog);
    if(one('[role=heading]',d).textContent!==p.dialog_title)fail('confirmation title');
    const groups=[...d.querySelectorAll('.DialogBodyText > div')].filter(e=>e.querySelector('[role=checkbox]'));
    const required=payload.filter(v=>p.slots[v.slot].rules.length);
    if(groups.length!==required.length)fail('confirmation groups');
    const checks=[];
    for(const v of required) {
        const matches=groups.filter(e=>e.firstElementChild.textContent===v.type);if(matches.length!==1)fail('confirmation category');
        const g=matches[0],c=[...g.querySelectorAll('[role=checkbox]')],expected=p.slots[v.slot].rules;
        if(c.length!==expected.length||c.some((e,i)=>e.textContent.trim()!==expected[i]))fail('confirmation rules');
        const img=one('img',g);if(img.src!==v.data)fail('confirmation image');
        checks.push(...c);
    }
    // React tracks each rule in parent and child state. Yield between native clicks.
    const unchecked=checks.find(c=>!c.querySelector('.DialogCheckbox')?.classList.contains('Active'));
    if(unchecked){unchecked.click();return {confirmed:false,rule_clicked:true};}
    const b=one('button[type=submit]',d);
    if(b.textContent.trim()!==p.confirm_text||b.classList.contains('Disabled')||b.disabled)fail('confirmation not enabled');
    b.click();return {confirmed:true};
}
fail('unknown action');
