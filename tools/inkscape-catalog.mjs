import { readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
const assets=[
 ['windows-x64','inkscape-1.4.4_2026-05-05_dcaf3e7-x64_mHK170m.7z',110359970,'c4dbd64a92628abe7d7316c43f9325396e4d48417866027ee3d993d4f5b54c6a'],
 ['linux-x64','Inkscape-1.4.4.AppImage',120236536,'d217fe05c92faaed5c3af46856b6299c98933dc722819cb5bc2ca052c5522166'],
 ['macos-arm64','Inkscape-1.4.4_arm64.dmg',156920591,'eacca94ab01e59467cdd5452a2867c3734450f9a4cfb3346956cc9b07f34f3f1'],
 ['macos-x64','Inkscape-1.4.4_x86_64.dmg',160146603,'17ff9f49b60115237cad9b60605950e26b11b04600e726a4513224aa373aee11']
]
for(const [platform,file,size,sha] of assets){
 const output='src-tauri/catalog/'+platform+'.json'
 const packages=platform==='windows-x64'?JSON.parse(JSON.parse(readFileSync(output,'utf8')).data).packages.filter(p=>p.id!=='inkscape'):[]
 packages.push({id:'inkscape',kind:'inkscape',revision:1,version:'1.4.4',url:'https://media.inkscape.org/dl/resources/file/'+file,size,sha})
 const json='release/'+platform+'.json'
 writeFileSync(json,JSON.stringify({platform,revision:2,packages},null,2))
 execFileSync(process.execPath,['tools/sign.mjs',json,output])
}
