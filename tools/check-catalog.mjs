import { readFileSync } from 'node:fs'
import { deepStrictEqual, equal, match } from 'node:assert/strict'
import { verify, createPublicKey } from 'node:crypto'

const root = new URL('../src-tauri/catalog/',import.meta.url)
const key = createPublicKey({format:'der',type:'spki',key:Buffer.concat([
 Buffer.from('302a300506032b6570032100','hex'),readFileSync(new URL('public.key',root))
])})
const targets = process.argv.slice(2)
for (const platform of targets.length ? targets : ['windows-x64','linux-x64']) {
 const signed = JSON.parse(readFileSync(new URL(platform+'.json',root)))
 equal(verify(null, Buffer.from(signed.data), key, Buffer.from(signed.signature,'hex')),true)
 const catalog = JSON.parse(signed.data)
 equal(catalog.platform, platform)
 deepStrictEqual(catalog.packages.map(p=>p.id).sort(),
   ['assimp','dasel','ffmpeg','image','inkscape','office','pandoc','pdf','vtracer'])
 for (const p of catalog.packages) {
   match(p.url,/^https:\/\/(github\.com|media\.inkscape\.org)\//)
   match(p.sha,/^[a-f0-9]{64}$/)
   equal(p.size>0,true)
 }
 console.log(platform,'verified 9 optional engines')
}
