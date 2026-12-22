import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { parse, compileScript } from 'vue/compiler-sfc'
import ts from 'typescript'
import * as vue from 'vue'

test('About panel credits ConvertX and opens the bundled license in each language', async () => {
  const {descriptor} = parse(readFileSync('src/InfoPanel.vue','utf8'))
  const {content} = compileScript(descriptor,{id:'panel',inlineTemplate:true})
  const js = ts.transpile(content,{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022})
  const calls = []
  const exports = {}
  const require = name => name==='vue' ? vue : {invoke:async (...args)=>{calls.push(args);return true}}
  new Function('require','exports',js)(require,exports)
  const host = {parentNode:n=>n.parent,nextSibling:()=>null,insert:(node,parent)=>{node.parent=parent;parent.children.push(node)},createElement:tag=>({tag,children:[]}),
    patchProp:(node,key,_,val)=>node[key]=val,setElementText:(node,val)=>node.text=val,
    createText:text=>({text,children:[]}),createComment:()=>({children:[]}),
    insertStaticContent:()=>[{},{}],remove:()=>{}}
  globalThis.document = {addEventListener(){},removeEventListener(){}}
  const flatten = node=>[node,...node.children.flatMap(flatten)]
  for (const language of ['sv','en','de']) {
    const root = {children:[]}
    vue.createRenderer(host).createApp(exports.default,{language,product:'ConvX',label:'About',version:'1',description:'Test'}).mount(root)
    await Promise.resolve(); await vue.nextTick()
    const nodes=flatten(root)
    assert.ok(nodes.some(n=>n.text?.includes('Emrik Östling')))
    for (const href of ['https://github.com/C4illin/ConvertX','license.txt','notices/THIRD_PARTY_NOTICES.txt']) {
      const link = nodes.find(n=>n.href===href)
      link.onClick({preventDefault(){},currentTarget:link})
    }
    assert.deepEqual(calls.splice(-3),[['visit',{url:'https://github.com/C4illin/ConvertX'}],['open_license',{appendix:false}],['open_license',{appendix:true}]])
  }
})
