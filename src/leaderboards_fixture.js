// Offline native creation transport. No Steam request is made.
const p = arguments[0];
const fields = Object.entries(p.fields).map(([name,spec]) => spec.kind === 'text'
    ? `<input name="${name}" type="text" value="${name.startsWith('limit')?'0':''}">`
    : `<select name="${name}">${spec.options.map(o=>{const i=o.indexOf(':');return `<option value="${o.slice(0,i)}">${o.slice(i+1)}</option>`;}).join('')}</select>`).join('');
document.body.innerHTML = `<div id="appFrame"><div class="appName">App Data Admin: Example (42)</div><div class="appLeaderboardsDisplay"><form id="create_leaderboard_form" method="POST" action="https://partner.steamgames.com/apps/editleaderboard/42"><input name="sessionid" type="hidden" value="fixtureSensitive"><input name="name" type="hidden" value=""><div class="leaderboard_update_error"></div>${fields}<a href="javascript:SubmitCreateLeaderboard( );">Create</a></form><div id="leaderboards_created"></div></div></div>`;
document.querySelector(p.root).append(document.createTextNode(p.empty_text));
window.created = 0;
window.fixtureLeaderboardRequests = [];
window.fixtureLeaderboardSuccess = true;
const hooks = {};
window.jQuery = value => {
    const es = typeof value === 'string' ? Array.from(document.querySelectorAll(value)) : [value];
    return {find(s){return jQuery(es[0].querySelector(s));},prop(k){return es[0][k];},
        text(s){es.forEach(e=>e.textContent=s);return this;},
        serialize(){return new URLSearchParams(new FormData(es[0])).toString();},
        off(n){delete hooks[n];return this;},on(n,h){hooks[n]=h;return this;}};
};
jQuery.ajax = options => {
    if (options.url !== 'https://partner.steamgames.com/apps/editleaderboard/42' || options.type !== 'POST') throw Error('Unexpected creation transport');
    const data = Object.fromEntries(new URLSearchParams(options.data));
    if (data.sessionid !== 'fixtureSensitive' || data.name !== '') throw Error('Native bindings lost');
    const {sessionid,name,...publicData} = data;
    fixtureLeaderboardRequests.push(publicData);
    const response={success:fixtureLeaderboardSuccess?1:0,message:fixtureLeaderboardSuccess?'Created':'Rejected',sessionid};
    if (fixtureLeaderboardSuccess) {
        const form=document.querySelector(p.create_form).cloneNode(true);
        form.id='leaderboard_100_edit_form';
        form.querySelector('a').remove();
        for (const [n,v] of Object.entries(data)) form.querySelector('[name="'+n+'"]').value=v;
        form.querySelector('[name=name]').value=btoa(data.newName);
        const root=document.querySelector(p.root);
        Array.from(root.childNodes).filter(n=>n.nodeType===Node.TEXT_NODE && n.textContent.trim()===p.empty_text).forEach(n=>n.remove());
        const card=document.createElement('div');card.className='leaderboard_info';card.append(form);root.append(card);
    }
    options.success(response);
    Object.values(hooks).forEach(h=>h({},{status:200,responseJSON:response},options));
};
window.SubmitCreateLeaderboard=(0,eval)('('+p.source+')');
