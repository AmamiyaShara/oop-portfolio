const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
(async () => {
  const {instance}=await WebAssembly.instantiate(fs.readFileSync(path.join(__dirname,"../pkg/residual_city.wasm")),{});
  const rust=instance.exports;
  assert.equal(rust.check_model(),7);
  const stressStart=performance.now();
  assert.ok(rust.check_population()>=100,"100-individual stress check failed");
  console.log(`100-individual Rust stress: ${Math.round(performance.now()-stressStart)} ms / 200 steps`);
  rust.reset();rust.frame(0,1440,900,0.35,0.72,0,0,1,0);
  const state=JSON.parse(new TextDecoder().decode(new Uint8Array(rust.memory.buffer,rust.state_ptr(),rust.state_len())));
  assert.equal(state.seeds[0].phase,"soil");
  assert.equal(state.seeds[0].cycle,1);
  assert.equal(state.seeds[0].habitat,-1);
  const anchors=new Set();
  for (let seed=1;seed<=5;seed++) {
    rust.reset();rust.set_visual_seed(seed);rust.test_step(16,1,0.8);
    const s=JSON.parse(new TextDecoder().decode(new Uint8Array(rust.memory.buffer,rust.state_ptr(),rust.state_len()))).seeds[0];
    assert.ok(s.habitat>=0,"Seed did not find a frame");
    anchors.add(`${s.habitat}:${Math.round(s.anchorX)}:${Math.round(s.anchorY)}`);
  }
  assert.ok(anchors.size>=2,"Attachment positions did not vary with scene seed");
  rust.reset();rust.set_visual_seed(247);rust.populate();
  for(let i=0;i<11;i++)rust.fast_forward(320,0.65,0.75,1,1);
  const colony=JSON.parse(new TextDecoder().decode(new Uint8Array(rust.memory.buffer,rust.state_ptr(),rust.state_len())));
  assert.ok(colony.births>30,"Population did not reproduce");
  assert.ok(colony.deaths>0,"Population did not die after seven cycles");
  rust.orbit(10000,10000);rust.zoom(-10000);rust.frame(0,1440,900,0.35,0.72,0,0,1,2);
  const camera=JSON.parse(new TextDecoder().decode(new Uint8Array(rust.memory.buffer,rust.state_ptr(),rust.state_len())));
  assert.ok(Math.abs(camera.yaw)<=0.56 && camera.pitch>=-0.58 && camera.zoom>=0.72,"Camera limits failed");
  console.log("PASS: Rust lifecycle, steering, maturation, reproduction, attachment variation, camera limits");
})().catch(e=>{console.error(e);process.exitCode=1;});
