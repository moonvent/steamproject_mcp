// Synthetic technical diff. Native read handlers run against a transport stub.
const p = arguments[0];
window.g_szBaseURL = 'https://partner.steamgames.com';
window.g_sessionID = 'fixture-sensitive';
window.fixtureRequests = [];
window.$ = id => document.getElementById(id);
window.ShowElement = id => { $(id).style.display = ''; };
window.HideElement = id => { $(id).style.display = 'none'; };
for (const [name,source] of Object.entries(p.sources)) window[name] = (0,eval)('(' + source + ')');
document.body.innerHTML = `<div id="appFrame"><div class="appName">Example (42)</div><div class="title2">Publish Changes</div><div id="pre_publish_actions"><a id="diff_link" href="javascript:void(0);" onclick='DiffApp( 42, "technical" );'>View Diffs</a><a href="javascript:void(0)" onclick="throw Error('Publication must not run')">Publish to Steam</a></div><input type="hidden" name="sessionid" value="fixture-sensitive"><textarea id="change_notes">fixture-sensitive</textarea><div id="appDiff"></div><div id="appOutput"></div></div>`;
window.Ajax = {Request:function(url,options) {
    if (url !== 'https://partner.steamgames.com/apps/diff/42' || options.method !== 'post' || options.parameters.section !== 'technical') throw Error('Unreviewed request');
    fixtureRequests.push({url,method:options.method,section:options.parameters.section});
    options.onSuccess({responseJSON:{opened:'App section "example" has uncommitted changes.<br>',diff:'=== Changes to "example" section (Revision 1 vs 2 )===<br><span title="i=0"><span class="diff_equal_elided">...</span>\n</span><del class="diff_delete">"limit"\t"2"\n</del><ins class="diff_insert">"limit"\t"3"\n</ins>'}});
}};
