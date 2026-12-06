const {createRequire}=require('node:module');
const {chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE || 'C:/Users/Owner/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json')('playwright');
const fs=require('node:fs/promises'), path=require('node:path'), assert=require('node:assert/strict');
const output=path.resolve('test/runs/2026-11-05-ui');
async function fixture(){
 const callbacks=new Map(),listeners=new Map();let serial=0;
 const part=(kind,label,p)=>({kind,label,path:p,available:true,evidence:'Synthetic test manifest inspected'});
 const make=(name,id)=>({key:id+'|c:/test/'+name,id,name,root:'C:/test/'+name,kind:'pinora',status:'ready',diagnostic:'Synthetic isolated UI fixture.',registered:true,workflows:['build','check','test','dev'],parts:[part('firmware','Firmware','C:/test/'+name+'/Firmware'),part('protocol','Shared protocol','C:/test/'+name+'/protocol'),part('ui','Desktop app','C:/test/'+name+'/UI')],sources:[{name:'led',firmware:'C:/test/'+name+'/Firmware/src/modules/actuators/led.rs',ui:'C:/test/'+name+'/UI/src/lib/Modules/Led/index.ts',available:true,declared:true}],provenance:{source:'C:/test/template',revision:null,cli_version:'0.1.0'},app_version:'0.8.0-alpha'});
 const a=make('garden_controller','8f31a240-1234-4abc-8abc-012345678901'), b=make('desk_light','b772c119-5678-4abc-8abc-012345678901');
 const initial={projects:[a,b,{...make('long_project_name_for_window_and_path_readability_checks','c772c119-5678-4abc-8abc-012345678901'),status:'missing',workflows:[],diagnostic:'Synthetic missing location'}],registry_path:'C:/test/registry/esp_rust_projects.json',registry_error:null,store_path:'C:/test/studio/studio.json',store:{schema_version:1,settings:{cli_path:'C:/test/pinora.exe',template_path:'C:/test/template',theme:'dark',view:'grid'},catalog:[],metadata:{[a.key]:{favorite:true,group:'Weekend builds',tags:['rust','garden'],notes:'Tune the sampling interval.\nKeep the board wiring documented.',tasks:[{id:'task-1',title:'Inspect sensor initialization',status:'doing',milestone:'First prototype'}]}},history:[]}};
 const state={workspace:JSON.parse(localStorage.getItem('studio-fixture')||'null')||initial,runs:[],requests:[],readyAtStart:false,scenario:'success',directory:null};
 const persist=()=>localStorage.setItem('studio-fixture',JSON.stringify(state.workspace));
 const emit=()=>listeners.forEach(l=>{if(l.event==='studio-operation')callbacks.get(l.handler)?.({event:'studio-operation',id:0,payload:'fixture-run'})});
 window.isTauri=true;window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_,id)=>listeners.delete(id)};
 window.__TAURI_INTERNALS__={transformCallback:cb=>{callbacks.set(++serial,cb);return serial},unregisterCallback:id=>callbacks.delete(id),invoke:async(cmd,args={})=>{
  if(cmd==='plugin:event|listen'){listeners.set(++serial,args);return serial}
  if(cmd==='plugin:event|unlisten')return;
  if(cmd==='load_workspace')return structuredClone(state.workspace);
  if(cmd==='list_operations')return structuredClone(state.runs);
  if(cmd==='save_metadata'){state.workspace.store.metadata[args.key]=structuredClone(args.metadata);persist();return}
  if(cmd==='save_settings'){state.workspace.store.settings=structuredClone(args.settings);persist();return}
  if(cmd==='plugin:dialog|open')return state.directory;
  if(cmd==='tool_diagnostics')return {cli_path:'C:/test/pinora.exe',compatible:true,version:'pinora 0.1.0',detail:'Synthetic diagnostics for browser-only UI verification.',tools:['just','cargo','bun','git'].map(name=>({name,path:'C:/test/tools/'+name+'.exe',detail:'Synthetic tool presence'}))};
  if(cmd==='plugin:clipboard-manager|write_text')return;
  if(cmd==='open_project_location'){state.requests.push(args);return}
  if(cmd==='export_operation')return null;
  if(cmd==='start_operation'){
   state.readyAtStart=[...listeners.values()].some(l=>l.event==='studio-operation');state.requests.push(args.request);
   const op={id:'fixture-'+Date.now(),project_key:args.request.project_key||null,label:args.request.action==='create'?'Create '+args.request.name:args.request.action,command:'C:/test/pinora.exe '+args.request.action,cwd:'C:/test/project',status:'running',started:Date.now(),ended:null,exit_code:null,message:'Preparing project template',progress:{task:'create',stage:'Started',message:'Preparing project template',detail:null,step:0,total:0},logs:[{sequence:1,time:Date.now(),stream:'stdout',text:'raw subprocess output',progress:null}],dropped:0};state.runs.unshift(op);
   if(state.scenario!=='running')setTimeout(()=>{op.progress={task:'create',stage:'Finished',message:'Template files copied',detail:null,step:3,total:3};op.status=state.scenario==='failure'?'failed':'succeeded';op.exit_code=state.scenario==='failure'?7:0;op.ended=Date.now();op.message=op.exit_code?'Process exited 7. Inspect stderr and retained destination.':'Process exited successfully.';op.logs.push({sequence:2,time:Date.now(),stream:'stderr',text:op.exit_code?'late diagnostic: synthetic failure':'synthetic warning',progress:null});emit()},700);
   return structuredClone(op);
  }
  if(cmd==='stop_operation'){const op=state.runs.find(o=>o.id===args.id);op.status='cancelled';op.ended=Date.now();op.message='Synthetic tree stopped';emit();return}
  throw new Error('Unexpected test invoke: '+cmd);
 }};
 window.__TEST={state,persist,emit,listeners};
 addEventListener('DOMContentLoaded',()=>{const label=document.createElement('div');label.textContent='SYNTHETIC UI TEST · NOT NATIVE INTEGRATION';label.style.cssText='position:fixed;bottom:2px;right:12px;z-index:1000;font:9px monospace;color:#81946f;pointer-events:none';document.body.append(label)});
}
async function main(){
 await fs.mkdir(output,{recursive:true});const browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});let count=0;
 try{
 const page=await browser.newPage({viewport:{width:1440,height:900}});const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(fixture);await page.goto('http://localhost:1420');await page.getByRole('heading',{name:'garden_controller',exact:true}).waitFor();
 async function shot(name){await page.screenshot({path:path.join(output,name+'.png')});}
 async function fit(){const dimensions=await page.evaluate(()=>({width:innerWidth,scroll:document.documentElement.scrollWidth}));assert.ok(dimensions.scroll<=dimensions.width,'No root horizontal clipping');count++}
 await shot('portfolio-dark-1440');await fit();
 await page.getByRole('textbox',{name:'Search projects'}).fill('nothing_here');await page.getByRole('heading',{name:'No matching projects'}).waitFor();count++;await page.getByRole('button',{name:'Clear search and filters'}).click();
 await page.getByRole('button',{name:'List view',exact:true}).click();await page.locator('.project-list').waitFor();count++;await shot('portfolio-list');await page.getByRole('button',{name:'Grid view',exact:true}).click();
 await page.getByRole('button',{name:/^garden_controller C:/}).click();await page.getByRole('heading',{name:'The parts. And the connections.'}).waitFor();
 await page.locator('.architecture-node').last().click();await page.locator('.part-inspector h3').filter({hasText:'Desktop app'}).waitFor();count++;await shot('architecture-dark-1440');
 await page.getByRole('button',{name:'Project plan',exact:false}).click();await page.getByRole('textbox',{name:'Project notes'}).fill('Updated synthetic note');await page.getByRole('textbox',{name:'New task title'}).fill('Verify local store');await page.getByRole('button',{name:'Add task',exact:true}).click();await page.getByRole('button',{name:'Save plan',exact:true}).click();await page.getByRole('button',{name:'Saved',exact:true}).waitFor();assert.equal(await page.evaluate(()=>Object.values(__TEST.state.workspace.store.metadata)[0].notes),'Updated synthetic note');count++;await shot('planning-dark-1440');
 await page.getByRole('button',{name:'Settings & tools',exact:true}).click();await page.getByText('CLI contract verified',{exact:true}).waitFor();await shot('settings-dark-1440');
 await page.getByRole('button',{name:'Paper',exact:true}).click();await page.getByRole('button',{name:'Save preferences',exact:true}).click();await page.waitForFunction(()=>!document.documentElement.classList.contains('dark'));count++;await shot('settings-light-1440');
 await page.getByRole('button',{name:/^Projects \d/}).click();await shot('portfolio-light-1440');
 for(const [w,h] of [[1280,800],[800,600]]){await page.evaluate(()=>{__TEST.state.workspace.store.settings.theme='light';__TEST.persist()});await page.reload();await page.getByRole('heading',{name:'garden_controller',exact:true}).waitFor();await page.setViewportSize({width:w,height:h});await fit();await shot('portfolio-light-'+w);await page.getByRole('button',{name:/^garden_controller C:/}).click();await fit();await shot('architecture-light-'+w);await page.getByRole('button',{name:'Settings & tools',exact:true}).click();await page.getByRole('button',{name:'Graphite',exact:true}).click();await page.getByRole('button',{name:'Save preferences',exact:true}).click();await page.waitForFunction(()=>document.documentElement.classList.contains('dark'));await page.getByRole('button',{name:/^Projects \d/}).click();await fit();await shot('portfolio-dark-'+w);await page.getByRole('button',{name:/^garden_controller C:/}).click();await shot('architecture-dark-'+w);await page.getByRole('button',{name:/^Projects \d/}).click();}
 await page.setViewportSize({width:1440,height:900});
 await page.getByRole('button',{name:'New project',exact:true}).click();await page.getByRole('textbox',{name:'Project name',exact:true}).fill('abc');await page.getByRole('textbox',{name:'Parent directory',exact:false}).fill('C:/test');
 await page.getByRole('button',{name:/Local template/}).click();await page.getByRole('button',{name:'Browse template directory'}).click();assert.equal(await page.getByRole('textbox',{name:'Project name',exact:true}).inputValue(),'abc');count++;
 await page.evaluate(()=>__TEST.state.scenario='running');await page.getByRole('button',{name:'Create project',exact:true}).click();await page.getByText('Preparing project template',{exact:true}).waitFor();assert.equal(await page.evaluate(()=>__TEST.state.readyAtStart),true);assert.equal(await page.locator('[role=progressbar]').getAttribute('aria-valuenow'),null);assert.equal(await page.evaluate(()=>__TEST.state.requests.at(-1).template),'C:/test/template');count++;await shot('create-indeterminate-dark');
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();await page.getByRole('button',{name:'Activity',exact:true}).click();await page.getByRole('heading',{name:'Create abc',exact:true}).waitFor();await shot('active-run-dark');await page.getByRole('button',{name:'Stop process tree'}).click();await page.getByText('Synthetic tree stopped',{exact:true}).waitFor();count++;
 await page.evaluate(()=>__TEST.state.scenario='failure');await page.getByRole('button',{name:/^Projects \d/}).click();await page.getByRole('button',{name:/^garden_controller C:/}).click();await page.getByRole('button',{name:/Check project/}).click();await page.getByText('Process exited 7. Inspect stderr and retained destination.',{exact:true}).waitFor();await page.getByText('late diagnostic: synthetic failure',{exact:true}).waitFor();count++;await shot('failed-run-dark');
 await page.keyboard.press('Control+k');await page.getByRole('dialog').waitFor();await page.getByRole('textbox',{name:'Command search'}).fill('garden');await page.getByRole('dialog').getByRole('button',{name:/garden_controller/}).waitFor();await page.keyboard.press('Escape');assert.equal(await page.getByRole('dialog').count(),0);count++;
 await page.reload();await page.getByRole('heading',{name:'garden_controller',exact:true}).waitFor();await page.getByRole('button',{name:/^garden_controller C:/}).click();await page.getByRole('button',{name:'Project plan',exact:false}).click();assert.equal(await page.getByRole('textbox',{name:'Project notes'}).inputValue(),'Updated synthetic note');count++;
 await page.evaluate(()=>{__TEST.state.workspace.registry_error='Synthetic corrupted registry; original preserved.';__TEST.state.workspace.projects=[];__TEST.persist()});await page.reload();await page.getByText('Registry needs attention',{exact:true}).waitFor();await shot('registry-error');count++;
 await page.evaluate(()=>{__TEST.state.workspace.registry_error=null;__TEST.persist()});await page.reload();await page.getByRole('heading',{name:'Your next idea belongs here.'}).waitFor();await shot('empty-portfolio');count++;
 await page.emulateMedia({reducedMotion:'reduce'});assert.equal(await page.evaluate(()=>getComputedStyle(document.querySelector('.workbench-drawing')).animationName),'none');count++;
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(output,'results.json'),JSON.stringify({passed:count,pageErrors:errors,screenshots:'Synthetic browser fixtures, separate native screenshots under integration/screenshots'},null,2));console.log('Passed '+count+' UI interaction/layout assertions; no page errors.');
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});


