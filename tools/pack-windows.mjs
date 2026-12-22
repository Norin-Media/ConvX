import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync,statSync,createReadStream,mkdirSync} from 'node:fs'
const platform='windows-x64', revision=1
const out='release'
mkdirSync(out,{recursive:true})
const packages=[]
async function add(id,version,paths,upstream){
 const file=platform+'-'+id+'-r'+revision+'.tar.gz'
 const path=upstream?.path??out+'/'+file
 if(!upstream){
   const args=['-czf',path,'--exclude=office/office.msi','--exclude=office/share/extensions/dict-*','--exclude=office/help','--exclude=office/System*','-C',id==='office'?'portable/clean':'portable/engines',...paths,'-C',process.cwd()+'/licenses', 'index.txt',...({office:['MPL-2.0.txt'],ffmpeg:['GPL-3.0.txt'],image:['ImageMagick.txt'],assimp:['assimp.txt'],dasel:['dasel.txt'],vtracer:['vtracer.txt']}[id])]
   execFileSync('tar.exe',args,{stdio:'inherit'})
 }
 const hash=createHash('sha256')
 for await(const chunk of createReadStream(path)) hash.update(chunk)
 const sha=hash.digest('hex')
 if(upstream&&sha!==upstream.sha)throw Error('Checksum '+id)
 const url=upstream?.url??'https://github.com/Norin-Media/ConvX-Engines/releases/download/windows-x64-r1/'+file
 const size=statSync(path).size
 packages.push({id,version,revision,size,sha,url,kind:upstream?'zip':'tar'})
 console.log(id,size)
}
await add('image','7.1.2-38',['image'])
await add('pdf','26.09.0',[],{path:'portable/pdf.zip',url:'https://github.com/oschwartz10612/poppler-windows/releases/download/v26.09.0-0/Release-26.09.0-0.zip',sha:'7a6f256a0ddf7536182246a5733331bf4677cbcc34f4663774947ad34556c8d0'})
await add('pandoc','3.15',[],{path:'portable/pandoc.zip',url:'https://github.com/jgm/pandoc/releases/download/3.15/pandoc-3.15-windows-x86_64.zip',sha:'e2a4ef90759932b574f4e4afcf624b7f8b9b14cbba8744e86266a9096d351247'})
await add('dasel','3.12.1',['dasel.exe'])
await add('assimp','6.0.6',['model'])
await add('vtracer','1.0.0',['vector'])
await add('ffmpeg','9.0.2',['ffmpeg.exe','notices'])
await add('office','26.8.4',['office'])
writeFileSync('release/windows.json',JSON.stringify({platform,revision,packages},null,2))
