// Glossa example catalogue (Apache-2.0), webfold-ai/glossa at
// 84b808738a8245d49890c9fcbcc75f1f53c02677. Run with the checkout path.
// This is an independent regression, not the historical brag-output recording.
const fs = require("node:fs");
const {createHash} = require("node:crypto");
const {chromium} = require("playwright");
const {join} = require("node:path");
const {pathToFileURL} = require("node:url");
const bytes = fs.readFileSync(join(process.argv[2], "examples/multi-framework-app/locales/pseudo.json"));
if (createHash("sha256").update(bytes).digest("hex") !== "7cc036bd7b5113f7356f68c594188dcdde49e7e1a45551d60e9a0372aca45125") throw Error("Unexpected Glossa catalogue");
const catalogue = JSON.parse(bytes);
const key = "Search resources";
const value = catalogue[key];
const file = join(__dirname, "index.html");
fs.writeFileSync(file, `<!doctype html>
<html><head><meta charset="utf-8"><style>
body { margin:0; }
#scene {position:relative;width:480px;height:208px;background-color:#101e32;}
#panel {position:absolute;left:24px;top:24px;width:432px;height:160px;background-color:#243650;border-radius:10px;}
#source, #pseudo {position:absolute;left:52px;width:372px;height:32px;font-family:"DejaVu Sans";font-size:22px;line-height:32px;color:#f9fafc;}
#source {top:48px;}
#pseudo {top:114px;color:#72e0c0;}
#bar {position:absolute;left:52px;top:94px;width:376px;height:3px;background-color:#516683;}
#cursor {position:absolute;left:52px;top:90px;width:32px;height:11px;background-color:#ffbd90;}
</style></head><body>
<div id="scene" data-composition-id="glossa-catalogue" data-width="480" data-height="208" data-duration="4">
<div id="panel"></div><div id="source">${key}</div><div id="pseudo">${value}</div>
<div id="bar"></div><div id="cursor"></div>
</div>
<script>
if(typeof gsap !== "undefined"){
 const tl=gsap.timeline({paused:true});
 tl.fromTo("#cursor",{x:0},{x:344,duration:3,ease:"none"},0);
 tl.fromTo("#pseudo",{opacity:0},{opacity:1,duration:2,ease:"none"},0);
}
</script>
</body></html>
`);
(async()=>{
 const browser=await chromium.launch({args:["--font-render-hinting=none"],executablePath:process.env.CHROMIUM_PATH || undefined});
 try {
 const page=await browser.newPage({viewport:{width:480,height:208},deviceScaleFactor:1});
 await page.goto(pathToFileURL(file).href);
 await page.evaluate(()=>document.fonts.ready);
 for(const n of [1,16,31,61,91]){
   await page.evaluate(t=>{
    document.querySelector("#cursor").style.transform="translateX("+(344*Math.min(1,t/3))+"px)";
    document.querySelector("#pseudo").style.opacity=Math.min(1,t/2);
   },(n-1)/30);
   await page.screenshot({path:join(__dirname,"reference","frame_"+String(n).padStart(6,"0")+".png")});
 }
 console.log(browser.version());
 } finally {await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});

