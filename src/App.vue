<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open } from '@tauri-apps/plugin-dialog'
import Packages from './Packages.vue'
import InfoPanel from './InfoPanel.vue'

const names = {sv:'Svenska', en:'English', de:'Deutsch'}
const labels = {
 sv:{drop:'Släpp filer här eller bläddra',add:'Lägg till fler filer',ready:'Släpp för att lägga till',hint:'Dokument · PDF · Bilder · Video · Ljud',language:'Språk',saveTo:'Spara i',same:'Samma mapp som originalet',choose:'Välj mapp',reset:'Återställ',start:'Konvertera',busy:'Konverterar',clear:'Rensa',unsupported:'Formatet stöds inte',error:'Kunde inte konvertera',show:'Visa i mapp',remove:'Ta bort',about:'Om ConvX',description:'Konvertera filer lokalt. Originalen behålls.',stop:'Stoppa efter denna fil',to:'till'},
 en:{drop:'Drop files or browse',add:'Add more files',ready:'Drop to add',hint:'Documents · PDF · Images · Video · Audio',language:'Language',saveTo:'Save to',same:'Same folder as original',choose:'Choose folder',reset:'Reset',start:'Convert',busy:'Converting',clear:'Clear',unsupported:'Unsupported format',error:'Conversion failed',show:'Show in folder',remove:'Remove',about:'About ConvX',description:'Convert files locally. Originals are kept.',stop:'Stop after this file',to:'to'},
 de:{drop:'Dateien ablegen oder auswählen',add:'Dateien hinzufügen',ready:'Zum Hinzufügen ablegen',hint:'Dokumente · PDF · Bilder · Video · Audio',language:'Sprache',saveTo:'Speichern in',same:'Ordner des Originals',choose:'Ordner wählen',reset:'Zurücksetzen',start:'Konvertieren',busy:'Konvertierung',clear:'Leeren',unsupported:'Format nicht unterstützt',error:'Konvertierung fehlgeschlagen',show:'Im Ordner anzeigen',remove:'Entfernen',about:'Über ConvX',description:'Dateien lokal konvertieren. Originale bleiben erhalten.',stop:'Nach dieser Datei stoppen',to:'nach'}
}
const language=ref((localStorage.lang || 'sv') as keyof typeof names)
const t=computed(()=>labels[language.value])
watch(language,v=>{localStorage.lang=v;document.documentElement.lang=v},{immediate:true})
type Row={path:string,ext:string,output:string[],error:string}
const manager=ref<InstanceType<typeof Packages>>()
const generation=ref(0)
async function refresh(){generation.value++;formats.value=await invoke('formats')}
const rows=ref<Row[]>([])
const formats=ref<Record<string,string[]>>({})
const target=ref<Record<string,string>>({})
const groups=computed(()=>Array.from(new Set(rows.value.map(r=>r.ext))).map(ext=>({ext,files:rows.value.filter(r=>r.ext===ext)})))
const pending=computed(()=>rows.value.filter(r=>target.value[r.ext]&&!r.output.length))
const drag=ref(false), busy=ref(false), stop=ref(false), current=ref(''), folder=ref<string>(localStorage.folder || ''),message=ref('')
watch(folder,v=>{localStorage.folder=v})
const basename=(path:string)=>path.split(/[\\/]/).pop()!
const display=(x:string)=>({odt:'ODT · LibreOffice Writer',ods:'ODS · LibreOffice Calc',odp:'ODP · LibreOffice Impress',docx:'DOCX · Word',xlsx:'XLSX · Excel',pptx:'PPTX · PowerPoint',plain:'TXT',md:'MD · Markdown'} as Record<string,string>)[x]||x.toUpperCase()
function add(paths:string[]){
 if(busy.value||document.querySelector?.('dialog[open]'))return
 for(const path of paths){
 if(rows.value.some(r=>r.path===path))continue
 const ext=basename(path).match(/\.([a-z0-9]+)$/i)?.[1]?.toLowerCase()||''
 if(!Object.hasOwn(target.value,ext))target.value[ext]=Object.hasOwn(formats.value,ext)?(formats.value[ext].find(x=>x!=='svg')||formats.value[ext][0]):''
 rows.value.push({path,ext,error:'',output:[]})
 }
}
async function browse(){
 const files=await open({multiple:true})
 if(files)add(files)
}
async function chooseFolder(){
 const dir=await open({directory:true})
 if(dir)folder.value=dir
}
async function start(){
 busy.value=true
 stop.value=false
 try{
 const choices=Array.from(new Set(pending.value.map(row=>row.ext))).map(ext=>[ext,target.value[ext]])
 const ready=await manager.value?.ensure(choices)
 const skipped=new Set<string>()
 if(ready===false)for(const choice of choices){
  if((await invoke<string[]>('requirements',{choices:[choice]})).length)skipped.add(choice[0])
 }
 for(const row of pending.value){
 if(skipped.has(row.ext))continue
 if(stop.value)break
 current.value=row.path
 row.error=''
 try{row.output=await invoke<string[]>('convert',{path:row.path,target:target.value[row.ext],folder:folder.value||null})}
 catch(e){row.error=String(e)}
 }
 }catch(e){message.value=String(e)}finally{busy.value=false;current.value=''}
}
onMounted(async()=>{
 try{
 formats.value=await invoke('formats')
 if(!Object.keys(formats.value).length) message.value='ConvX · No conversion engines found'
 await getCurrentWebview().onDragDropEvent(({payload})=>{
 drag.value=!busy.value && ['enter','over'].includes(payload.type)
 if(payload.type==='drop')add(payload.paths)
 })
 }catch(e){message.value=String(e)}
})
</script>
<template>
<main :class="{dragging:drag}">
 <button class="drop" :class="{compact:rows.length}" :disabled="busy" @click="browse">
 <svg viewBox="0 0 48 48" fill="none" aria-hidden="true"><rect x="5" y="6" width="38" height="36" rx="8"/><path d="M13 19h22l-6-6m6 16H13l6 6"/></svg>
 <span>{{drag?t.ready:rows.length?t.add:t.drop}}</span><small v-if="!rows.length">{{t.hint}}</small>
 </button>
 <div v-if="rows.length" class="queue">
 <section v-for="g in groups" :key="g.ext">
 <header class="quality"><strong>{{g.ext.toUpperCase()||'—'}} ({{g.files.length}})</strong>
 <template v-if="target[g.ext]">{{t.to}}
 <select v-model="target[g.ext]" :aria-label="g.ext+' '+t.to" :disabled="busy" @change="g.files.forEach(r=>{r.output=[];r.error=''})">
 <option v-for="x in formats[g.ext]" :key="x" :value="x">{{display(x)}}</option>
 </select></template><small v-else class="error">{{t.unsupported}}</small></header>
 <ul><li v-for="r in g.files" :key="r.path">
 <div class="name"><strong :title="r.path">{{basename(r.path)}}</strong><small v-if="r.error" class="error" :title="r.error">{{t.error}} · {{r.error}}</small></div>
 <button v-if="r.output.length" class="saved" :title="r.output[0]" @click="invoke('reveal',{path:r.output[0]})">{{t.show}} ↗ {{r.output.length>1?'('+r.output.length+')':''}}</button>
 <template v-if="current===r.path"><small>{{t.busy}}…</small><progress/></template>
 <button v-if="!busy" class="reset" :aria-label="t.remove" @click="rows=rows.filter(item=>item!==r)">×</button>
 </li></ul></section></div>
 <div class="actions clear" v-if="rows.length">
 <button v-if="!busy" @click="rows=[]">{{t.clear}}</button>
 <button v-if="busy" :disabled="stop" @click="stop=true">{{t.stop}}</button>
 <button v-else class="primary" :disabled="!pending.length" @click="start">{{t.start}} ({{pending.length}})</button>
 </div>
 <p v-if="message" class="notice error">{{message}}</p>
</main>
<footer>
    <div class="destination">
      <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M3 7V5h6l2 2h10v12H3z"/></svg>
      <span>{{ t.saveTo }}</span>
      <button class="folder" :disabled="busy" :title="folder || t.choose" @click="chooseFolder">{{ folder ? basename(folder) : t.same }} <span>⌄</span></button>
      <button v-if="folder && !busy" class="reset" :aria-label="t.reset" :title="t.reset" @click="folder = ''">×</button>
    </div>
    <div class="footer-actions">
      <Packages ref="manager" :language="language" :busy="busy" @changed="refresh"/>
      <label class="language" :title="t.language + ' · ' + names[language]">
        <svg aria-hidden="true" viewBox="0 0 60 36">
          <g v-if="language === 'sv'"><path fill="#006aa7" d="M0 0h60v36H0z"/><path fill="#fecc02" d="M18 0h7v36h-7zM0 15h60v7H0z"/></g>
          <g v-else-if="language === 'de'"><path d="M0 0h60v12H0z"/><path fill="#d00" d="M0 12h60v12H0z"/><path fill="#ffce00" d="M0 24h60v12H0z"/></g>
          <g v-else><path fill="#012169" d="M0 0h60v36H0z"/><path stroke="white" stroke-width="7" d="m0 0 60 36m0-36L0 36"/><path stroke="#c8102e" stroke-width="2.5" d="m0 0 60 36m0-36L0 36"/><path stroke="white" stroke-width="12" d="M30 0v36M0 18h60"/><path stroke="#c8102e" stroke-width="7" d="M30 0v36M0 18h60"/></g>
        </svg>
        <span aria-hidden="true">⌄</span>
        <select v-model="language" :aria-label="t.language"><option v-for="(name, code) in names" :key="code" :lang="code" :value="code">{{ name }}</option></select>
      </label>
      <InfoPanel :key="generation" product="ConvX" version="0.3.0" :label="t.about" :description="t.description" :language="language" />
    </div>
  </footer>
</template>
