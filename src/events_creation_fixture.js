// Synthetic local chooser. No remote draft allocation, Save or publication.
const p=arguments[0];
window.__eventCreationFixture=42;
window.eventCreationCategoryCalls=0;
window.eventCreationType=null;
document.body.innerHTML='<h1>Select A Category</h1><a href="https://store.steampowered.com/app/42/Demo">Demo</a><div class="EventCategory"><div class="QmdcYBJFpFQ-">A Game Update</div><div class="xkrQPFDH0LI-"><div class="BYKv3JMwS54-">Regular Update</div></div></div>';
const e=13;
const g=()=>{window.eventCreationCategoryCalls++;};
const category=document.querySelector(p.creation_steps.category.selector);
const categoryHandler=eval('('+p.creation_steps.category.handler+')');
category.__reactPropsFixture={onClick:categoryHandler};
category.onclick=categoryHandler;
const type=document.querySelector(p.creation_steps.type.selector);
const makeType=function(n){return eval('('+p.creation_steps.type.handler+')');};
const typeHandler=makeType.call({onCategoryChoice(n){window.eventCreationType=n;}},13);
type.__reactPropsFixture={onClick:typeHandler};
type.onclick=event=>{event.stopPropagation();typeHandler();};
