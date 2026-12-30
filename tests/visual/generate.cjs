// Reference renderer for the committed visual fixture. Requires Playwright only to regenerate.
const {chromium}=require("playwright");
const path=require("node:path");
const {pathToFileURL}=require("node:url");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH || undefined});
 try{
 const page=await browser.newPage({viewport:{width:320,height:180},deviceScaleFactor:1});
 await page.goto(pathToFileURL(path.join(__dirname,"index.html")).href);
 for (const n of [1,30,60,105,150,210,240,300,360,420,480,510,540,570,599]){
  await page.evaluate(t=>{
   const ramp=(start,length)=>Math.max(0,Math.min((t-start)/length,1));
   document.querySelector("#signal").style.transform="translateX("+(192*ramp(1,6))+"px)";
   document.querySelector("#mark").style.opacity=1-0.9*ramp(8,4);
   document.querySelector("#pill").style.transform="translateY("+(26*ramp(14,3))+"px)";
  },(n-1)/30);
  await page.screenshot({path:path.join(__dirname,"reference","frame_"+String(n).padStart(6,"0")+".png")});
 }
 console.log(browser.version());
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
