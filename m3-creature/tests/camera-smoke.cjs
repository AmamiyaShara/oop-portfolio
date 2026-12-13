const path=require("node:path");
const assert=require("node:assert/strict");
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||path.join(process.env.USERPROFILE,".cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright"));
(async()=>{
  const browser=await chromium.launch({executablePath:"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true,args:["--use-fake-device-for-media-stream","--use-fake-ui-for-media-stream"]});
  try{
    const context=await browser.newContext({permissions:["camera"]});
    const page=await context.newPage();
    const errors=[]; page.on("pageerror",e=>errors.push(e.stack||e.message));
    page.on("requestfailed",request=>errors.push(`REQUEST ${request.url()} ${request.failure()?.errorText}`));
    await page.goto("http://127.0.0.1:4173/m5-habitat/");
    await page.waitForFunction(()=>window.__windSacState?.rust);
    await page.click("#camera-start");
    await page.waitForFunction(()=>window.ml5?.handPose);
    await page.waitForFunction(()=>/已開啟|無法使用鏡頭/.test(document.querySelector("#camera-status").textContent),null,{timeout:60000});
    const status=await page.locator("#camera-status").textContent();
    assert.match(status,/已開啟/,status);
    assert.ok(await page.locator("#camera-preview video").count());
    await page.screenshot({path:path.join(require("node:os").tmpdir(),"power-plant-camera-smoke.png")});
    await page.waitForTimeout(1000);
    assert.deepEqual(errors,[],"Detection loop failed while camera was active");
    await page.click("#camera-stop");
    assert.equal(await page.locator("#camera-preview video").count(),0);
    assert.deepEqual(errors,[]);
    console.log("PASS: M5 ml5 model and fake camera start/stop");
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
