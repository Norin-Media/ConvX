<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

const props=defineProps<{language:'sv'|'en'|'de',busy:boolean}>()
const emit=defineEmits<{changed:[]}>()
const texts={
 sv:{title:'Konverteringspaket',intro:'Vilka filer vill du kunna konvertera?',need:'Paket som behövs för ditt val',hint:'Hämta en gång och konvertera sedan offline. Du kan lägga till fler format senare.',download:'Hämta',later:'Senare',close:'Stäng',cancel:'Avbryt',all:'Välj alla',none:'Avmarkera',remove:'Ta bort',confirm:'Ta bort paketet?',update:'Sök uppdateringar',ok:'Inga uppdateringar hittades.',included:'Ingår',installing:'Installerar',local:'Fortsätt utan hämtning',license:'Licenser',resume:'Återuppta',discard:'Rensa hämtning',space:'Installerat',saved:'Hämtat',types:['Office-dokument','PDF-dokument','Bilder','Video och ljud','Dokument och e-böcker','Datafiler','3D-modeller','Vektorisera bilder','Vektorgrafik']},
 en:{title:'Conversion packages',intro:'Which files would you like to convert?',need:'Packages needed for this conversion',hint:'Download once and convert offline. You can add more formats later.',download:'Download',later:'Later',close:'Close',cancel:'Cancel',all:'Select all',none:'Deselect all',remove:'Remove',confirm:'Remove package?',update:'Check for updates',ok:'No updates found.',included:'Included',installing:'Installing',local:'Continue without downloading',license:'Licenses',resume:'Resume',discard:'Discard download',space:'Installed',saved:'Downloaded',types:['Office documents','PDF documents','Images','Video and audio','Documents and e-books','Data files','3D models','Trace images','Vector graphics']},
 de:{title:'Konvertierungspakete',intro:'Welche Dateien möchten Sie konvertieren?',need:'Benötigte Pakete',hint:'Einmal herunterladen und offline konvertieren. Weitere Formate lassen sich später hinzufügen.',download:'Herunterladen',later:'Später',close:'Schließen',cancel:'Abbrechen',all:'Alle auswählen',none:'Auswahl aufheben',remove:'Entfernen',confirm:'Paket entfernen?',update:'Updates suchen',ok:'Keine Updates gefunden.',included:'Enthalten',installing:'Installation',local:'Ohne Download fortfahren',license:'Lizenzen',resume:'Fortsetzen',discard:'Download löschen',space:'Installiert',saved:'Heruntergeladen',types:['Office-Dokumente','PDF-Dokumente','Bilder','Video und Audio','Dokumente und E-Books','Datendateien','3D-Modelle','Bilder vektorisieren','Vektorgrafiken']}
}
const t=computed(()=>texts[props.language])
const engines:Record<string,string>={office:'LibreOffice',pdf:'Poppler',image:'ImageMagick',ffmpeg:'FFmpeg',pandoc:'Pandoc',dasel:'Dasel',assimp:'Assimp',vtracer:'VTracer',inkscape:'Inkscape'}
type Pack={id:string,version:string,size:number,installed:string|null,disk:number,bundled:boolean,update:boolean,partial:number,cached:boolean}
const dialog=ref<HTMLDialogElement>()
const items=ref<Pack[]>([]), selected=ref<string[]>([]), needed=ref<string[]>([])
const working=ref(false), first=ref(false), error=ref(''), note=ref(''), active=ref(''), received=ref(0), removing=ref('')
const visible=computed(()=>items.value.filter(p=>!needed.value.length||needed.value.includes(p.id)))
const options=computed(()=>visible.value.filter(p=>p.installed===null||p.update))
const chosen=computed(()=>options.value.filter(p=>selected.value.includes(p.id)))
const disk=computed(()=>items.value.reduce((n,p)=>n+p.disk,0))
const total=computed(()=>chosen.value.reduce((n,p)=>n+p.size-p.partial,0))
const mb=(bytes:number)=>(bytes/1e6).toLocaleString(props.language,{maximumFractionDigits:1})+' MB'
let resolve:((ready:boolean)=>void)|undefined
let stopped=false
async function load(action='list',id=''){
 items.value=await invoke<Pack[]>('packages',{action,id})
 if(action!=='list')emit('changed')
}
function show(ids:string[]=[],initial=false){
 first.value=initial;needed.value=ids;error.value='';note.value='';removing.value=''
 selected.value=initial?options.value.filter(p=>['office','pdf','image','ffmpeg','pandoc'].includes(p.id)).map(p=>p.id):[...ids]
 dialog.value?.showModal()
}
function finish(ok=false){
 localStorage.packagesSeen='1'
 dialog.value?.close()
 resolve?.(ok);resolve=undefined
}
async function ensure(choices:string[][]){
 const ids=await invoke<string[]>('requirements',{choices})
 if(!ids.length)return true
 await load()
 return new Promise<boolean>(done=>{resolve=done;show(ids)})
}
defineExpose({ensure})
async function action(name:string,id=''){
 working.value=true;error.value='';note.value='';stopped=false;removing.value=''
 try{
 if(name==='install'){
 for(const p of chosen.value){
 if(stopped)break
 active.value=p.id;received.value=p.partial
 await load(name,p.id)
 }
 if(!stopped && (first.value||needed.value.length && !options.value.length))finish(true)
 else selected.value=[]
 }else{
 await load(name,id)
 if(name==='refresh'){
 selected.value=options.value.filter(p=>p.update).map(p=>p.id)
 if(!selected.value.length)note.value=t.value.ok
 }
 }
 }catch(e){
 if(!stopped)error.value=String(e)
 await load().catch(()=>{})
 }finally{active.value='';working.value=false}
}
onMounted(async()=>{
 try{
 await listen<number>('package-progress',e=>{received.value=e.payload}).catch(()=>{})
 await load()
 if(!localStorage.packagesSeen && items.value.length && items.value.every(p=>p.installed===null) && !props.busy)show([],true)
 }catch(e){error.value=String(e)}
})
</script>
<template>
<button class="gear" :title="t.title" :aria-label="t.title" :disabled="busy" @click="show();load().catch(e=>error=String(e))">
<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"><circle cx="12" cy="12" r="3.2"/><path d="M10 2h4l.7 2.8 2 .9 2.5-1.3 2.1 3.5-2.1 2.1v4l2.1 2.1-2.1 3.5-2.5-1.3-2 .9L14 22h-4l-.7-2.8-2-.9-2.5 1.3-2.1-3.5L4.8 14v-4L2.7 7.9l2.1-3.5 2.5 1.3 2-.9z"/></svg>
</button>
<dialog ref="dialog" :aria-label="t.title" @cancel.prevent="!working && finish()">
<h2>{{needed.length?t.need:first?t.intro:t.title}}</h2>
<p>{{t.hint}} <strong v-if="disk">{{t.space}} · {{mb(disk)}}</strong></p>
<div class="list">
<div v-for="p in visible" :key="p.id" class="pack">
<label>
<input v-if="p.installed===null||p.update" type="checkbox" v-model="selected" :value="p.id" :disabled="working||!!needed.length">
<span v-else class="check">✓</span>
<span><strong>{{t.types[Object.keys(engines).indexOf(p.id)]}}</strong>
<small>{{engines[p.id]}} {{p.installed??p.version}} {{p.update?' → '+p.version:''}}<template v-if="p.partial && !working"> · {{t.saved}} {{mb(p.partial)}}</template></small></span>
</label>
<small v-if="p.bundled">{{t.included}}</small>
<small v-else-if="active===p.id">{{received===p.size?t.installing:mb(received)+' / '+mb(p.size)}}</small>
<small v-else-if="p.installed===null||p.update">{{p.partial?t.resume:''}} {{mb(p.size-p.partial)}}</small>
<small v-else>{{mb(p.disk)}}</small>
<button v-if="p.cached && !needed.length && !working" :title="t.discard" @click="action('discard',p.id)">{{t.discard}}</button>
<button v-if="p.installed!==null&&!p.bundled&&!needed.length" :disabled="working" @click="removing===p.id?action('remove',p.id):removing=p.id">{{removing===p.id?t.confirm:t.remove}}</button>
<progress v-if="active===p.id" :value="received" :max="p.size"/>
</div>
</div>
<p v-if="error" class="error" role="alert">{{error}}</p><p v-if="note">{{note}}</p>
<div class="controls">
<button v-if="active" @click="stopped=true;invoke('cancel_package')">{{t.cancel}}</button>
<template v-else-if="!working">
<button v-if="!needed.length&&options.length" @click="selected=chosen.length===options.length?[]:options.map(p=>p.id)">{{chosen.length===options.length?t.none:t.all}}</button>
<button v-if="!first&&!needed.length&&items.some(p=>p.size&&!p.bundled)" @click="action('refresh')">{{t.update}}</button>
<button v-if="!first&&!needed.length" @click="invoke('open_license',{appendix:false}).catch(e=>error=String(e))">{{t.license}}</button>
<button class="end" @click="finish()">{{needed.length?t.local:first?t.later:t.close}}</button>
<button v-if="options.length" class="go" :disabled="!chosen.length" @click="action('install')">{{t.download}} · {{mb(total)}}</button>
</template><small v-else>…</small>
</div>
</dialog>
</template>
<style scoped>
.gear{display:grid;place-items:center;padding:5px;color:#637896;border-radius:50%}
.gear:hover{background:#edf2fa}
dialog{width:min(540px,95vw);border:1px solid #dce2ea;border-radius:13px;padding:16px 18px;color:#233046;box-shadow:0 15px 44px #14213922;max-height:94vh}
dialog[open]{display:flex;flex-direction:column}
dialog::backdrop{background:#25334745}
h2{font-size:17px;margin:0}p{font-size:12px;margin:4px 0 10px;overflow-wrap:anywhere}
.list{overflow:auto;min-height:64px;border-block:1px solid #dee4ed}
.pack,.controls,label{display:flex;gap:8px;align-items:center}
.pack{padding:7px 2px;position:relative}
.pack+.pack{border-top:1px solid #edf0f4}
label{flex:1;cursor:pointer}strong{font-size:13px;font-weight:600}
input,.check{accent-color:#304c80;width:16px;height:16px;margin:3px;color:#18714c;text-align:center}
small{display:block;font-size:11px}
.controls{margin-top:12px;flex-wrap:wrap;gap:5px}
dialog button{font-size:12px;padding:5px;color:#304c80}
dialog button:hover{text-decoration:underline}
.end{margin-left:auto}
.go{border-radius:6px;background:#304c80;color:white;padding:8px 12px}
</style>
