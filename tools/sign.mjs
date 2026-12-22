import { generateKeyPairSync, createPublicKey, sign } from 'node:crypto'
import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { homedir } from 'node:os'
const dir=join(homedir(),'.convx-signing')
const file=join(dir,'packages.pem')
if(process.argv[2]==='init'){
 mkdirSync(dir,{recursive:true,mode:0o700})
 if(!existsSync(file)){
  const {privateKey}=generateKeyPairSync('ed25519')
  writeFileSync(file,privateKey.export({format:'pem',type:'pkcs8'}),{mode:0o600,flag:'wx'})
 }
 const key=createPublicKey(readFileSync(file)).export({format:'der',type:'spki'}).subarray(-32)
 writeFileSync('src-tauri/catalog/public.key',key,{flag:'wx'})
}else{
 const data=readFileSync(process.argv[2],'utf8')
 const key=readFileSync(file)
 if(!createPublicKey(key).export({format:'der',type:'spki'}).subarray(-32).equals(readFileSync('src-tauri/catalog/public.key')))throw Error('Wrong publisher')
 const signature=sign(null,Buffer.from(data),key).toString('hex')
 writeFileSync(process.argv[3],JSON.stringify({data,signature}))
}
