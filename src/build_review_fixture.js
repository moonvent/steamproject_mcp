// Offline landing page. The transport simulates acknowledgement and queue state.
const p = arguments[0];
window.g_sessionID = 'fixtureSensitive';
window.fixtureReviewRequests = [];
window.fixtureReviewSuccess = true;
window.$ = value => typeof value === 'string' ? document.getElementById(value) : value;
window.g_bIsMobileController = true;
window.Prototype = {Browser:{MobileSafari:true}};
window.Effect = {Appear:function(){this.cancel=()=>{};}};
window.modalSizing = () => {};
window.RegisterPopupDismissal = () => {};
window.hideModal = id => { $(id).style.display='none'; };
HTMLElement.prototype.setOpacity = function(value){this.style.opacity=value;};
HTMLElement.prototype.show = function(){this.style.display='block';};
HTMLElement.prototype.identify = function(){return this.id;};
window.ShowAlertDialog = () => { window.fixtureReviewAlert = true; };
for (const [name,source] of Object.entries(p.sources)) {
    window[name] = (0,eval)('(' + source.replaceAll('{app}','42').replaceAll('{sessionid}',g_sessionID) + ')');
}
const hooks = {};
window.$J = value => {
    const elements = typeof value === 'string' ? Array.from(document.querySelectorAll(value)) : [value];
    return {length:elements.length,
        prop(key,v){elements.forEach(e=>{e[key]=v;});return this;},
        toggleClass(name,on){elements.forEach(e=>e.classList.toggle(name,on));return this;},
        off(name){delete hooks[name];return this;},
        on(name,handler){hooks[name]=handler;return this;}};
};
$J.parseJSON = JSON.parse;
const assertions = Object.entries(p.assertions).map(([key,a])=>{
    const items = key==='all_listed_features_implemented'?'<div class="feature_list"><div class="feature_tag">Example feature</div></div>':
        key==='all_promised_languages_present'?'<div class="feature_list"><div class="feature_tag">English</div></div>':'';
    return `<div class="checkboxRow"><input type="checkbox" class="confirm_build_ready_checkbox" id="${a.selector.slice(1)}" onchange="UpdateBuildReadySubmitState();"><label for="${a.selector.slice(1)}"><b>${a.label}</b></label></div><div class="checkboxDetails">Example requirement.${items}</div>`;
}).join('');
document.body.innerHTML = `<div class="AdminPageContent"><div id="landingWelcome"><div class="appName">Example (42)<br>Game</div></div><div class="releaseStep"><div class="stepState blue">Checklist complete</div><div class="content"><span class="title checklistComplete">Game Build</span><a href="#" onclick="showModal('confirm_build_ready_dialog'); return false;">Mark as ready for review...</a></div></div><div id="confirm_build_ready_dialog" style="display:none"><h2 class="title_text">Mark build ready for review</h2>${assertions}<textarea id="confirm_build_ready_dialog_textarea"></textarea><button id="confirm_build_ready_submit" disabled onclick="MarkBuildReadyForReview()">Update</button></div></div><div id="modalBG"></div><input type="hidden" value="fixtureSensitive">`;
$J.ajax = options => {
    if (options.url !== 'https://partner.steamgames.com/apps/markbuildforreview/42' || options.type !== 'POST'
        || options.data.sessionid !== 'fixtureSensitive') throw Error('Unexpected fixture review request');
    fixtureReviewRequests.push({url:options.url,method:options.type,notes:options.data.notes,
        all_checked:BAllBuildReadyCheckboxesChecked()});
    setTimeout(()=>{
        if (fixtureReviewSuccess) {
            document.querySelector('.releaseStep > .content').innerHTML = '<span class="title checklistComplete">Game Build</span><p class="inprogress"><span>'+p.queue_text+'</span></p><p class="request_date">Submitted for review on 1 Nov</p>';
            hideModal('confirm_build_ready_dialog');
        }
        // The live native success callback reloads the page. This offline transport
        // retains the fixture and supplies the equivalent acknowledgement/state.
        const xhr = {status:200,responseJSON:{success:fixtureReviewSuccess?1:0,sessionid:'fixtureSensitive'}};
        Object.values(hooks).forEach(handler=>handler({},xhr,options));
    },1);
};
