// Whole-library adapter for Boulder's scheduler, supervised rounds, lifecycle and merge gate.
import * as fs from "node:fs"
import { join, resolve } from "node:path"
import { tmpdir } from "node:os"
import { execFileSync, spawnSync } from "node:child_process"
import { createHash } from "node:crypto"

const [boulderDir, cacheDir, outputDir] = Bun.argv.slice(2)
if (!outputDir || !boulderDir || !cacheDir || !process.env.OPENCODE_BIN)
  throw Error("usage: OPENCODE_BIN=... RUST_TOOLCHAIN=... CMAKE_PREFIX=... bun campaign/run.ts BOULDER DEP_CACHE NEW_OUTPUT")
const campaign = import.meta.dir
const root = resolve(campaign,".."), cache = resolve(cacheDir), out = resolve(outputDir)
fs.mkdirSync(out) // never reuse another run's artifacts
const engine = resolve(boulderDir,"src/orchestrator")
const {dispatch, loadTasks} = await import(join(engine,"scheduler.ts"))
const {runRounds} = await import(join(engine,"roundLoop.ts"))
const {runTree} = await import(join(engine,"agentLifecycle.ts"))
const {mergeGate} = await import(join(engine,"git.ts"))
const repo = join(out,"product")
const model = "openai/gpt-6.2-sol"
const hash = (s: string) => createHash("sha256").update(s).digest("hex")
function git(dir:string,...args:string[]) {
  return execFileSync("git",["-C",dir,...args],{encoding:"utf8"}).trimEnd()
}
function json(path:string, data:unknown) {
  fs.writeFileSync(path+".new",JSON.stringify(data,null,2)+"\n")
  fs.renameSync(path+".new",path)
}
const version = "b7b11cfadc6d56a1b86130027359246e836a723a"
fs.mkdirSync(repo)
const scaffold = ["include","verify","tests","Cargo.toml","Cargo.lock","CMakeLists.txt","LICENSE"]
for (const path of git(root,"ls-tree","-r","--name-only",version,"--",...scaffold).split("\n")) {
  fs.mkdirSync(resolve(repo,path,".."),{recursive:true})
  fs.writeFileSync(join(repo,path),execFileSync("git",["-C",root,"show",version+":"+path]))
}
git(repo,"init","-q","-b","main")
git(repo,"config","user.name","Boulder FP16 campaign")
git(repo,"config","user.email","campaign@localhost")
git(repo,"add",".")
git(repo,"commit","-qm","Freeze integration and independent verifier with no Rust implementation")
const seed = git(repo,"rev-parse","HEAD")
const contract = JSON.parse(fs.readFileSync(join(repo,"verify/contract.json"),"utf8"))
const input = ["fp16/fp16.h","fp16/bitcasts.h"].map(p=>git(join(cache,"fp16"),"show",contract.pin+":include/"+p).replace(/\/\*[\s\S]*?\*\//g,"")).join("\n")
const spec = `Implement the complete upstream FP16 host library below in a single Rust 2021 lib.rs, stable Rust 1.90, no dependencies. Return only the complete Rust file, no tools. No include!, external files, subprocesses, I/O or FFI imports. Export every public function using the exact ABI/names from these declarations. Preserve unsigned wrapping arithmetic, sign of zero, signaling/quiet NaN differences for bits vs values, alternate-format saturation, and use round-to-nearest ties-even as upstream. Implement the separate two native IEEE symbols using hardware on x86_64 with detected F16C, including current MXCSR rounding and native NaN behavior, and AArch64 hardware conversions. Portable exported IEEE C symbols must stay portable regardless of Cargo feature. Rust public functions should select native for feature native or target native (use separate Rust names and export_name where needed). Avoid unsafe except for guarded CPU intrinsics or AArch64 scalar conversion. Bitcasts must compile to register copies.
Declarations:
`+["bitcasts.h","fp16.h"].map(f=>fs.readFileSync(join(repo,"include/fp16",f),"utf8")).join("\n")+"\nOriginal C:\n"+input
const tasks = await loadTasks(campaign)
let accepted=false, feedback="", prior=""
const journal=join(out,"state.json")
const result=await runRounds({
  loadState: async()=>({round:0,history:[]}), saveState:async(s:unknown)=>json(journal,s),
  markAbandoned:async()=>{},goalReached:async()=>accepted,budgetExhausted:async()=>false,
  runRound:async(round:number)=>{
    const [assignment]=dispatch(tasks,1,`agent/round${round}-`)
    const task=assignment.task
    const turn=join(out,"round-"+round)
    fs.mkdirSync(turn)
    const home=fs.mkdtempSync(join(tmpdir(),"boulder-fp16-home-"))
    const data=join(home,"data/opencode")
    fs.mkdirSync(data,{recursive:true,mode:0o700})
    const auth=join(process.env.HOME!,".local/share/opencode/auth.json")
    fs.symlinkSync(auth,join(data,"auth.json"))
    const prompt=spec+(prior?"\nPrior candidate:\n"+prior:"")+(feedback?"\nLast verification diagnostic:\n"+feedback:"")
    const dir=join(turn,"empty");fs.mkdirSync(dir)
    const config={model,plugin:[],mcp:{},instructions:[],share:"disabled",permission:{"*":"deny"},enabled_providers:["openai"]}
    let code="", diagnostic=""
    try {
      const run=await runTree({command:process.env.OPENCODE_BIN,args:["run","--pure","--format","json","--dir",dir,"-m",model,"--title","FP16 migration",prompt],cwd:dir,timeoutMs:task.timeoutMs,
        env:{HOME:home,XDG_DATA_HOME:join(home,"data"),XDG_CONFIG_HOME:join(home,"config"),XDG_STATE_HOME:join(home,"state"),XDG_CACHE_HOME:join(home,"cache"),OPENCODE_CONFIG_DIR:join(home,"config/opencode"),OPENCODE_CONFIG_CONTENT:JSON.stringify(config),OPENCODE_DISABLE_AUTOUPDATE:"1",OPENCODE_DISABLE_CLAUDE_CODE:"1"}})
      const events=run.stdout.trim().split("\n").filter(Boolean).map((l:string)=>JSON.parse(l))
      const body=events.filter((e:any)=>e.type==="text").map((e:any)=>e.part.text).join("\n").trim()
      json(join(turn,"worker.json"),{seed,engine:git(resolve(boulderDir),"rev-parse","HEAD"),model,pure:true,branch:assignment.branch,timeoutMs:task.timeoutMs,elapsedMs:run.durationMs,exit:run.exitCode,timedOut:run.timedOut,promptSha256:hash(prompt),events:events.map((e:any)=>e.type),responseSha256:hash(body)})
      if(run.exitCode!==0||run.timedOut||run.straysAfter||!body||!events.some((e:any)=>e.type==="step_finish")) throw Error("worker produced no completed response")
      code=(body.match(/^```(?:rust|rs)?\s*\n([\s\S]*?)\n```$/)?.[1]??body)+"\n"
    } catch(e){diagnostic=String(e)} finally {fs.rmSync(home,{force:true,recursive:true})}
    if(code){
      prior=code
      git(repo,"switch","-qc",assignment.branch)
      fs.mkdirSync(join(repo,"src"),{recursive:true})
      fs.writeFileSync(join(repo,"src/lib.rs"),code)
      git(repo,"add","src/lib.rs");git(repo,"commit","-qm","OpenCode whole-library candidate")
      const candidate=git(repo,"rev-parse","HEAD")
      const verdict=mergeGate(repo,assignment.branch,()=>{
        const fd=fs.openSync(join(turn,"gate.log"),"w")
        try{
          const r=spawnSync("bash",[join(campaign,"check.sh"),repo,cache,turn],{stdio:["ignore",fd,fd],timeout:600000})
          return r.status===0 && fs.existsSync(join(turn,"report.json"))
        }finally{fs.closeSync(fd)}
      })
      accepted=verdict==="merged"
      json(join(turn,"gate.json"),{candidate,sourceSha256:hash(code),verdict,main:git(repo,"rev-parse","HEAD")})
      if(!accepted){
        const log=fs.readFileSync(join(turn,"gate.log"),"utf8")
        diagnostic=log.split("\n").filter(l=>/error|failed|oracle=|panic|mismatch|ValueError|denied/i.test(l)).slice(-30).join("\n") || log.slice(-2200)
      }
    }
    feedback=diagnostic
    console.log("round",round,accepted?"accepted":diagnostic)
    return [{taskId:task.id,passRate:Number(accepted),passed:Number(accepted),total:1,produced:accepted?["src/lib.rs"]:[],continuationAllowed:!accepted}]
  }
},3)
json(join(out,"result.json"),result)
if(!accepted)process.exitCode=1
