const path=require("node:path"),assert=require("node:assert/strict");
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||path.join(process.env.USERPROFILE,".cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright"));
const output=process.env.QA_OUTPUT||require("node:os").tmpdir();
(async()=>{
  const browser=await chromium.launch({executablePath:"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  try{
    const page=await browser.newPage({viewport:{width:1440,height:900}});
    const errors=[];page.on("pageerror",e=>errors.push(e.message));
    await page.goto("http://127.0.0.1:4173/m3-creature/");
    await page.waitForFunction(()=>window.__windSacState?.rust);
    const shot=async name=>page.screenshot({path:path.join(output,"rust-"+name+".png")});
    await shot("overview");
    await page.check("#view-building");
    await page.waitForFunction(()=>document.querySelector("#view-building").checked && window.__windSacState?.eyeY < -18);
    await shot("building");
    const beforeZoom=await page.evaluate(()=>__windSacState.zoom);
    await page.mouse.move(850,420);await page.mouse.wheel(0,-300);
    await page.waitForTimeout(120);
    assert.ok(await page.evaluate(()=>__windSacState.zoom<1),"Wheel zoom in failed");
    await shot("zoom-in");
    await page.mouse.wheel(0,600);await page.waitForTimeout(120);
    assert.ok(await page.evaluate(value=>__windSacState.zoom>value,beforeZoom),"Wheel zoom out failed");
    await page.mouse.down({button:"right"});await page.mouse.move(1350,850,{steps:10});await page.mouse.up({button:"right"});
    assert.ok(await page.evaluate(()=>Math.abs(__windSacState.yaw)<=0.561 && __windSacState.pitch>=-0.581),"Orbit escaped finished scene");
    await shot("orbit-edge");
    const beforePan=await page.evaluate(()=>[__windSacState.panX,__windSacState.panY]);
    await page.mouse.move(850,420);await page.mouse.down({button:"middle"});
    await page.mouse.move(940,460,{steps:6});await page.mouse.up({button:"middle"});
    assert.ok(await page.evaluate(value=>__windSacState.panX!==value[0]&&__windSacState.panY!==value[1],beforePan),"Middle drag did not pan");
    await shot("pan-edge");
    await page.click("#sound-toggle");
    assert.equal(await page.evaluate(()=>windSacAudio.enabled),true,"Audio did not start");
    assert.equal(await page.evaluate(()=>windSacAudio.contextState),"running","Audio context is suspended");
    await page.waitForFunction(()=>windSacAudio.level>0.001);
    const stageKinds=["settle","emerge","hook","drift","attach","night1","night2","night3","sprout","bud","bloom","wilt","release","wilt","fall","settle"];
    for(let stage=0;stage<=15;stage++){
      const kind=stageKinds[stage];
      const before=await page.evaluate(name=>windSacAudio.cueCounts[name]||0,kind);
      await page.selectOption("#preview-stage",String(stage));
      await page.waitForFunction(({name,count})=>(windSacAudio.cueCounts[name]||0)>count,{name:kind,count:before},{timeout:10000});
    }
    const cues=await page.evaluate(()=>windSacAudio.cueCounts);
    for(const kind of ["settle","emerge","hook","drift","attach","night1","night2","night3","sprout","bud","bloom","wilt","release","fall"])
      assert.ok(cues[kind]>=1,`Missing ${kind} stage sound: ${JSON.stringify(cues)}`);
    await page.selectOption("#preview-cycle","7");
    await page.selectOption("#preview-stage","14");
    await page.waitForFunction(()=>__windSacState.observed.phase==="falling");
    const beforeEnd=await page.evaluate(()=>windSacAudio.cueCounts.end||0);
    await page.selectOption("#preview-stage","15");
    await page.waitForFunction(count=>(windSacAudio.cueCounts.end||0)>count,beforeEnd);
    await page.click("#resume-button");
    await page.click("#reset-button");
    await page.waitForFunction(()=>__windSacState.preview===false && __windSacState.time>0 && __windSacState.time<1 && __windSacState.observed.phase==="soil");
    const beforeEmerge=await page.evaluate(()=>windSacAudio.cueCounts.emerge||0);
    await page.evaluate(()=>__rustEngine.test_step(4,1,0.8));
    await page.waitForFunction(count=>(windSacAudio.cueCounts.emerge||0)>count,beforeEmerge);
    await page.waitForTimeout(200);
    const beforeHook=await page.evaluate(()=>windSacAudio.cueCounts.hook||0);
    await page.evaluate(()=>__rustEngine.test_step(6,1,0.8));
    await page.waitForFunction(count=>(windSacAudio.cueCounts.hook||0)>count,beforeHook);
    await page.click("#sound-toggle");
    assert.equal(await page.evaluate(()=>windSacAudio.enabled),false,"Audio did not mute");
    await page.check("#view-overview");
    assert.equal(await page.evaluate(()=>__rustEngine.check_model()),7);
    await page.check("#speed-1",{force:true});
    const normalStart=await page.evaluate(()=>__windSacState.time);
    await page.waitForTimeout(300);
    const normalDelta=(await page.evaluate(()=>__windSacState.time))-normalStart;
    await page.check("#speed-12",{force:true});
    const fastStart=await page.evaluate(()=>__windSacState.time);
    await page.waitForTimeout(300);
    const fastDelta=(await page.evaluate(()=>__windSacState.time))-fastStart;
    assert.ok(fastDelta>normalDelta*7,"12x speed control did not accelerate simulation");
    await page.check("#speed-1",{force:true});
    await page.selectOption("#preview-stage","10");
    await page.selectOption("#preview-cycle","7");
    await page.selectOption("#preview-day","7");
    await page.waitForTimeout(150);
    const previewTime=await page.evaluate(()=>__windSacState.time);
    const previewGrowth=await page.evaluate(()=>__windSacState.observed.growth);
    await shot("flower");
    await page.waitForTimeout(250);
    assert.ok(await page.evaluate(t=>__windSacState.time>t,previewTime),"Preview scene must keep moving");
    assert.notEqual(await page.evaluate(()=>__windSacState.observed.growth),previewGrowth,"Preview flower must animate");
    for(let i=0;i<16;i++){
      await page.selectOption("#preview-stage",String(i));
      await page.waitForTimeout(50);
      const s=await page.evaluate(()=>__windSacState);
      assert.ok(s.eyeY<=-18,"Camera underground");
      if(i>=5&&i<=7)assert.equal(s.observed.growth,0);
    }
    await page.selectOption("#preview-stage","12");
    await page.waitForTimeout(100);await shot("reproduction");
    await page.mouse.move(900,450);await page.mouse.down({button:"right"});
    await page.mouse.move(1200,850,{steps:12});await page.mouse.up({button:"right"});
    assert.ok(await page.evaluate(()=>__windSacState.eyeY<=-18 && __windSacState.pitch<=-0.1));
    await page.selectOption("#preview-stage","1");
    await page.waitForTimeout(100);await shot("crack");
    await page.click("#resume-button");
    await page.waitForFunction(()=>__windSacState.preview===false);
    await page.click("#reset-button");
    const visualSeed=await page.evaluate(()=>__windSacState.visualSeed);
    await page.click("#reset-button");
    assert.notEqual(await page.evaluate(()=>__windSacState.visualSeed),visualSeed,"Scene variation did not change");
    await page.evaluate(()=>{
      __rustEngine.test_step(40,1,0.8);
      for(let n=0;n<3;n++){__rustEngine.test_step(9,0,0.8);__rustEngine.test_step(4,1,0.8);}
      for(let d=0;d<6;d++){__rustEngine.test_step(8,1,0.8);__rustEngine.test_step(8,0,0.8);__rustEngine.test_step(0.1,1,0.8);}
    });
    await page.waitForTimeout(100);
    assert.equal(await page.evaluate(()=>__windSacState.seeds.length),1,"Early reproduction");
    await page.evaluate(()=>{__rustEngine.test_step(8,1,0.8);__rustEngine.test_step(8,0,0.8);__rustEngine.test_step(1,1,0.8);});
    await page.waitForTimeout(100);
    assert.equal(await page.evaluate(()=>__windSacState.seeds.length),3,"No reproduction after day seven");
    await page.evaluate(()=>{
      __rustEngine.test_step(40,1,0.8);
      for(let n=0;n<3;n++){__rustEngine.test_step(9,0,0.8);__rustEngine.test_step(4,1,0.8);}
      for(let d=0;d<7;d++){__rustEngine.test_step(8,1,0.8);__rustEngine.test_step(8,0,0.8);__rustEngine.test_step(0.2,1,0.8);}
    });
    await page.waitForTimeout(100);
    assert.ok(await page.evaluate(()=>__windSacState.seeds.some(s=>s.generation===1&&s.offspring>0)),"Descendants cannot reproduce");
    await shot("colony");
    await page.click("#reset-button");await page.check("#view-individual");
    const colors=await page.evaluate(()=>{
      noLoop();draw();const gl=drawingContext,p=new Uint8Array(gl.drawingBufferWidth*gl.drawingBufferHeight*4);
      gl.readPixels(0,0,gl.drawingBufferWidth,gl.drawingBufferHeight,gl.RGBA,gl.UNSIGNED_BYTE,p);
      const colors=new Set();for(let i=0;i<p.length;i+=160)colors.add(p[i]+","+p[i+1]+","+p[i+2]);loop();return colors.size;
    });
    assert.ok(colors>20,"Blank canvas");
    await page.setViewportSize({width:390,height:844});
    await page.selectOption("#preview-stage","10");await page.waitForTimeout(150);await shot("mobile");
    const overflow=await page.evaluate(()=>[...document.querySelectorAll(".controls input,.controls button,.phase-browser select,#resume-button,.specimen")].filter(el=>{
      const r=el.getBoundingClientRect();return r.right>innerWidth+1||r.left<0||r.bottom>innerHeight;
    }).map(el=>el.id||el.className));
    assert.deepEqual(overflow,[]);assert.deepEqual(errors,[]);
    console.log("PASS: Rust WASM, speed, previews, reproduction, wheel zoom, orbit, middle pan, audio signal, scene variation, WebGL, mobile");
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
