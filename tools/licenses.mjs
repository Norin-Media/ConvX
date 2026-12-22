import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync, existsSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const engine = 'portable/engines'
const read = path => readFileSync(path, 'utf8').replaceAll('\r\n','\n').trim()
const parts = [read('licenses/index.txt')]
const add = (name, body) => parts.push('===== ' + name + ' =====\n\n' + body)
const windows = process.platform === 'win32'
if (windows) parts.push('FFmpeg dependency notices are available separately in the About panel\nand in notices/THIRD_PARTY_NOTICES.txt beside this file.')
const tools = ['ConvertX','Inkscape','assimp','dasel','pandoc','poppler','ImageMagick','MPL-2.0','GPL-3.0']
tools.push('vtracer')
if (windows) tools.push('poppler-windows')
for (const file of ['LICENSE','LICENSE-MIT','LICENSE-APACHE']) add('ConvX · '+file,read(file))
for (const tool of tools) add(tool,read('licenses/'+tool+'.txt'))

const run = (tool,args) => execFileSync(tool,args,{encoding:'utf8',maxBuffer:64*1024*1024})
const target = run('rustc',['-vV']).match(/host: (\S+)/)[1]
const {packages} = JSON.parse(run('cargo',['metadata','--locked','--format-version','1',
  '--manifest-path','src-tauri/Cargo.toml','--filter-platform',target]))
const texts = new Map()
const inventory = []
function collect(name, license, url, dir) {
  const fallback = [
    [/^dlopen2/, 'licenses/dlopen2.txt'],
    [/^libappindicator-sys /, join(dirname(dir),'libappindicator-0.9.0','LICENSE-MIT')],
    [/^webview2-com/, 'licenses/webview2-rs.txt'],
    [/^alloc-stdlib /, 'licenses/rust-alloc-no-stdlib.txt'],
    [/^selectors /, 'licenses/MPL-2.0.txt'],
    [/^@rolldown\/binding-/, 'node_modules/rolldown/LICENSE'],
    [/^(tauri-plugin |@tauri-apps\/cli-)/, 'node_modules/@tauri-apps/cli/LICENSE-MIT']
  ].find(([pattern])=>pattern.test(name))?.[1]
  const files = readdirSync(dir,{withFileTypes:true}).filter(f=>f.isFile() && /^(licen[cs]e|copying|notice|third-party-license)([-. _]|$)/i.test(f.name))
  const refs = []
  if (!files.length && fallback) files.push({name:fallback,fallback})
  for (const f of files) {
    const body = read(f.fallback ?? join(dir,f.name))
    if (!body || body.includes('\0')) continue
    if (!texts.has(body)) texts.set(body,{id:texts.size+1,owners:[]})
    const text = texts.get(body)
    text.owners.push(name+' · '+f.name)
    refs.push('#'+text.id)
  }
  inventory.push([name,license,refs.join(', ') || 'See project license',url].join(' · '))
}
for (const p of packages) if (p.source) collect(p.name+' '+p.version,p.license||'See license file',
  'https://crates.io/crates/'+p.name+'/'+p.version,dirname(p.manifest_path))
for(const [dir, info] of Object.entries(JSON.parse(read('package-lock.json')).packages)){
  if (!dir || !existsSync(dir+'/package.json')) continue
  const p = JSON.parse(read(dir+'/package.json'))
  collect(p.name+' '+p.version,info.license||p.license||'See license file','https://www.npmjs.com/package/'+p.name,dir)
}
add('Dependency inventory · '+target,inventory.sort().join('\n'))
for(const [text,{id,owners}] of texts) add('License #'+id+' · '+owners.join(', '),text)
for (const f of ['office/license.txt','office/NOTICE','image/NOTICE.txt','notices/SOURCE.txt',
 'LibreOffice.app/Contents/Resources/LICENSE','ubuntu-copyright.txt','brew-notices.txt']){
  const path=join(engine,f)
  if(existsSync(path)) add(f,read(path))
}
writeFileSync(join(engine,'license.txt'),parts.join('\n\n')+'\n')
console.log(inventory.length,'packages,',texts.size,'distinct notices')
