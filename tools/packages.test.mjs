import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import assert from 'node:assert/strict'
import ts from 'typescript'
import { parse } from 'vue/compiler-sfc'
import { computed, ref, watch } from 'vue'

function component(file, names, values, exports) {
 const source=parse(readFileSync('src/'+file+'.vue','utf8')).descriptor.scriptSetup.content
 const script=ts.transpile(source.replace(/^import .+$/gm,''),{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None})
 return new Function('ref','computed','watch',...names,script+'\nreturn {'+exports+'}')(ref,computed,watch,...values)
}
for(const accept of [true,false])test('mixed queue and missing Office package, accept='+accept,async()=>{
 let office=false, opened=false
 const converted=[]
 const invoke=async (name,args)=>{
  if(name==='packages'){
   if(args.action==='install'){assert.equal(args.id,'office');office=true}
   return [{id:'office',installed:office?'1':null,size:100,partial:0},{id:'pdf',installed:'1',size:20,partial:0}]
  }
  if(name==='requirements')return !office&&args.choices.some(c=>c[0]==='docx')?['office']:[]
  if(name==='convert'){converted.push(args.path);return [args.path+'.'+args.target]}
  throw Error(name)
 }
 const panel=component('Packages',['defineProps','defineEmits','defineExpose','onMounted','invoke','localStorage'],
 [()=>({language:'sv'}),()=>()=>{},()=>{},()=>{},invoke,{}],'ensure,dialog,action,finish,chosen')
 panel.dialog.value={showModal(){opened=true},close(){opened=false}}
 const app=component('App',['localStorage','document','onMounted','invoke'],[{},{documentElement:{}},()=>{},invoke],
 'start,formats,add,manager,pending')
 app.manager.value={ensure:panel.ensure}
 app.formats.value={docx:['odt'],pdf:['txt']}
 app.add(['first.docx','second.docx','test.pdf'])
 const running=app.start()
 await new Promise(resolve=>setImmediate(resolve))
 assert.ok(opened)
 assert.deepEqual(panel.chosen.value.map(p=>p.id),['office'])
 assert.equal(converted.length,0)
 if(accept)await panel.action('install')
 else panel.finish(false)
 await running
 assert.equal(opened,false)
 assert.deepEqual(converted,accept?['first.docx','second.docx','test.pdf']:['test.pdf'])
 assert.equal(app.pending.value.length,accept?0:2)
})
