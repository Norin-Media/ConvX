import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync, createReadStream, statSync } from 'node:fs'

const platform = process.argv[2]
if (!['linux-x64','macos-arm64','macos-x64'].includes(platform)) throw Error('Expected platform')
const linux = platform === 'linux-x64'
const dir = linux ? 'dist-linux' : 'dist-' + platform
const versions = linux ? {
 office:'7.3.7.2',pdf:'22.02.0',image:'6.9.11-60',ffmpeg:'4.4.2',
 pandoc:'3.15',assimp:'5.2',dasel:'3.12.1'
} : JSON.parse(readFileSync(dir + '/versions.json'))
const file = 'src-tauri/catalog/' + platform + '.json'
const old = JSON.parse(JSON.parse(readFileSync(file)).data)
const packages = [old.packages.find(p => p.id === 'inkscape')]
const [triple, digest] = {
 'linux-x64':['x86_64-unknown-linux-musl','813381aa7daeb0423033145f8b8f95e730334fe3857bacdc338167e3af9cd4f8'],
 'macos-arm64':['aarch64-apple-darwin','8f2715f767e0028446668bd25d9043fa3c6623e76a34ed11f1130272a6a6a39d'],
 'macos-x64':['x86_64-apple-darwin','165d1c63d513046c9caa58ad91b47b7b13d25f3dc019c22f871a11df8a4dcdf2']
}[platform]
for (const id of ['vtracer','office','image','pdf','ffmpeg','pandoc','assimp','dasel']) {
 const vector = id === 'vtracer'
 const filename = id + '.tar.gz'
 const path = dir + '/' + filename
 const hash = createHash('sha256')
 for await (const chunk of createReadStream(path)) hash.update(chunk)
 const sha = hash.digest('hex')
 if (vector && sha !== digest) throw Error('Unexpected VTracer build')
 const url = vector ? 'https://github.com/visioncortex/vtracer/releases/download/1.0.0/vtracer-'+triple+'.tar.gz'
   : 'https://github.com/Norin-Media/ConvX-Engines/releases/download/'+platform+'-r1/'+filename
 const version = vector ? '1.0.0' : versions[id]
 if (!version) throw Error('Missing version '+id)
 packages.push({id,version,revision:1,size:statSync(path).size,sha,url,kind:'tar'})
}
const input = dir + '/catalog.json'
writeFileSync(input,JSON.stringify({platform,revision:3,packages},null,2))
execFileSync(process.execPath,['tools/sign.mjs',input,file])
