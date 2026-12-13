const path = require("node:path");
const assert = require("node:assert/strict");
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || path.join(process.env.USERPROFILE,".cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright"));
(async () => {
  const browser = await chromium.launch({executablePath:"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  try {
    const page = await browser.newPage({viewport:{width:1440,height:900}});
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto("http://127.0.0.1:4173/m4-population/");
    await page.waitForFunction(() => window.__windSacState?.populationMode);
    assert.equal(await page.evaluate(() => __windSacState.population),30);
    assert.ok(await page.evaluate(() => new Set(__windSacState.seeds.map(s => Math.round(s.geneSail*10))).size > 2),"Founder variation missing");
    await page.screenshot({path:path.join(__dirname,"../../m4-population/overview.png")});
    const before = await page.evaluate(() => __windSacState.time);
    await page.getByRole("button",{name:"快轉一天"}).click();
    await page.waitForFunction(t => window.__windSacState.time > t + 35,before,{timeout:30000});
    assert.ok(await page.evaluate(() => __windSacState.population >= 30));
    await page.getByRole("button",{name:"快轉七天"}).click();
    await page.waitForFunction(() => window.__windSacState.births > 30,null,{timeout:30000});
    assert.ok(await page.evaluate(() => __windSacState.seeds.some(s => s.generation > 0)),"Children were not created");
    await page.getByRole("button",{name:"開花"}).click();
    await page.waitForFunction(() => __windSacState.preview && __windSacState.observed.growth > .7);
    const growth = await page.evaluate(() => __windSacState.observed.growth);
    await page.waitForTimeout(250);
    assert.notEqual(await page.evaluate(() => __windSacState.observed.growth),growth,"Stage preview remained static");
    await page.goto("http://127.0.0.1:4173/m5-habitat/");
    await page.waitForFunction(() => window.__windSacState?.populationMode);
    await page.getByRole("button",{name:"模擬陣風"}).click();
    await page.waitForFunction(() => document.querySelector("#gesture-label").textContent.includes("陣風") && __windSacState.wind > .7);
    await page.getByRole("button",{name:"模擬遮光"}).click();
    await page.waitForFunction(() => document.querySelector("#gesture-label").textContent.includes("遮蔭") && __windSacState.sunlight < .2);
    await page.screenshot({path:path.join(__dirname,"../../m5-habitat/overview.png")});
    await page.waitForFunction(() => document.querySelector("#gesture-label").textContent === "自然循環",null,{timeout:8000});
    assert.deepEqual(errors,[]);
    console.log("PASS: M4 30 founders, variation, live fast-forward, animated preview; M5 manual wind/shade and recovery");
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode=1; });
