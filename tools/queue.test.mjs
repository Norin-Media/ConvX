import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import assert from 'node:assert/strict'
import ts from 'typescript'
import { parse } from 'vue/compiler-sfc'
import { computed, ref, watch } from 'vue'

// Exercise the real queue with a fake Tauri bridge and no desktop session.
test('mixed drop, duplicate, failed document, retry and independent targets', async () => {
  const source = parse(readFileSync('src/App.vue','utf8')).descriptor.scriptSetup.content
  const js = ts.transpile(source.replace(/^import .+$/gm,''), {
    target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None
  })
  const calls = []
  let mount, drag
  const bridge = async (name, opts) => {
    if(name === 'formats') return {docx:['odt','pdf'],pdf:['txt','png']}
    assert.equal(name,'convert')
    calls.push(opts.target)
    if(calls.length===1) throw Error('Unreadable')
    return [opts.path+'.'+opts.target]
  }
  const app = new Function('ref','computed','watch','localStorage','document','onMounted',
    'getCurrentWebview','invoke',js+'\nreturn {groups,target,start,pending,rows}')(
    ref,computed,watch,{}, {documentElement:{}}, fn=>mount=fn,
    ()=>({onDragDropEvent:fn=>drag=fn}), bridge)
  await mount()
  drag({payload:{type:'drop',paths:['a.DOCX','b.docx','b.docx','c.pdf','d.unknown']}})
  assert.deepEqual(app.groups.value.map(g=>g.files.length),[2,1,1])
  app.target.value.pdf='png'
  await app.start()
  assert.deepEqual(calls,['odt','odt','png'])
  assert.match(app.rows.value[0].error,/Unreadable/)
  assert.equal(app.pending.value.length,1)
  await app.start()
  assert.deepEqual(calls,['odt','odt','png','odt'])
  assert.equal(app.pending.value.length,0)
})
