/* Original procedural windwell soundscape; no recorded samples. */
(() => {
  let context, master, compressor, analyser, spatial, air, hiss, leaves, motor, harmonic, bloom, burstBuffer;
  let enabled = false, volume = 0.7, level = 0, previousPreviewStage, previousLight, lastUpdate = 0, lastCueAt = -Infinity;
  let previousSeeds = new Map();
  let pendingCues = [];
  const cueCounts = Object.create(null);
  const smooth = (param, value, now, time = 0.16) => param.setTargetAtTime(value, now, time);

  function noise(type, frequency) {
    const buffer = context.createBuffer(1, context.sampleRate * 2, context.sampleRate);
    const samples = buffer.getChannelData(0);
    let drift = 0;
    for (let i = 0; i < samples.length; i++) {
      drift = (drift + 0.055 * (Math.random() * 2 - 1)) / 1.055;
      samples[i] = drift * 3 + (Math.random() * 2 - 1) * 0.17;
    }
    const source = context.createBufferSource(), filter = context.createBiquadFilter(), gain = context.createGain();
    source.buffer = buffer; source.loop = true;
    filter.type = type; filter.frequency.value = frequency; gain.gain.value = 0;
    source.connect(filter).connect(gain).connect(spatial); source.start();
    return { filter, gain };
  }
  function tone(type, frequency) {
    const source = context.createOscillator(), gain = context.createGain();
    source.type = type; source.frequency.value = frequency; gain.gain.value = 0;
    source.connect(gain).connect(spatial); source.start();
    return { source, gain };
  }
  function start() {
    if (context) return;
    context = new AudioContext();
    master = context.createGain(); master.gain.value = 0;
    compressor = context.createDynamicsCompressor(); compressor.threshold.value = -18; compressor.ratio.value = 2;
    analyser = context.createAnalyser(); analyser.fftSize = 1024;
    spatial = context.createStereoPanner();
    spatial.connect(compressor).connect(analyser).connect(master).connect(context.destination);
    air = noise("lowpass", 360); hiss = noise("bandpass", 1100); leaves = noise("highpass", 1700);
    motor = tone("sine", 54); harmonic = tone("triangle", 109); bloom = tone("sine", 220);
    burstBuffer = context.createBuffer(1, context.sampleRate, context.sampleRate);
    const grains = burstBuffer.getChannelData(0);
    for (let i = 0; i < grains.length; i++) grains[i] = Math.random() * 2 - 1;
  }
  function chime(frequency, duration, level, pan = 0, options = {}) {
    if (!enabled || !context) return;
    const now = context.currentTime + (options.delay || 0);
    const source = context.createOscillator(), gain = context.createGain(), panner = context.createStereoPanner();
    source.type = options.type || "sine"; source.frequency.setValueAtTime(frequency, now);
    source.frequency.exponentialRampToValueAtTime(frequency * (options.slide || 0.88), now + duration);
    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.exponentialRampToValueAtTime(level, now + Math.min(options.attack || 0.04, duration * 0.4));
    gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);
    panner.pan.value = pan;
    source.connect(gain).connect(panner).connect(compressor);
    source.onended = () => { source.disconnect(); gain.disconnect(); panner.disconnect(); };
    source.start(now); source.stop(now + duration + 0.02);
  }
  function rustle(frequency, duration, amount, pan = 0, delay = 0) {
    if (!enabled || !context) return;
    const now = context.currentTime + delay;
    const source = context.createBufferSource(), filter = context.createBiquadFilter();
    const envelope = context.createGain(), panner = context.createStereoPanner();
    source.buffer = burstBuffer; source.loop = true;
    filter.type = "bandpass"; filter.frequency.value = frequency; filter.Q.value = 0.6;
    envelope.gain.setValueAtTime(0.0001, now);
    envelope.gain.exponentialRampToValueAtTime(amount, now + Math.min(0.035, duration * 0.3));
    envelope.gain.exponentialRampToValueAtTime(0.0001, now + duration);
    panner.pan.value = pan;
    source.connect(filter).connect(envelope).connect(panner).connect(compressor);
    source.onended = () => { source.disconnect(); filter.disconnect(); envelope.disconnect(); panner.disconnect(); };
    source.start(now, Math.random() * 0.35);
    source.stop(now + duration + 0.02);
  }
  function cue(kind, pan = 0, strength = 1, force = false) {
    if (!enabled || !context) return false;
    const now = context.currentTime;
    if (!force && now - lastCueAt < 0.16) return false;
    lastCueAt = now;
    cueCounts[kind] = (cueCounts[kind] || 0) + 1;
    const note = (f, d, a, options = {}) => chime(f, d, a * strength, pan, options);
    const grain = (f, d, a, delay = 0) => rustle(f, d, a * strength, pan, delay);
    switch (kind) {
      case "settle": grain(270, 0.32, 0.10); note(180, 0.5, 0.025, {slide: 0.7}); break;
      case "emerge": grain(950, 0.65, 0.10); note(220, 0.55, 0.035, {slide: 1.45}); break;
      case "hook": grain(2500, 0.11, 0.07); note(810, 0.18, 0.055, {type: "triangle", slide: 1.08}); break;
      case "drift": grain(1400, 0.8, 0.08); note(330, 0.65, 0.021, {slide: 1.35}); break;
      case "attach": grain(3000, 0.12, 0.11); note(690, 0.32, 0.075, {type: "triangle", slide: 0.7}); break;
      case "young": note(280, 0.43, 0.03, {slide: 1.18}); break;
      case "night1": note(294, 0.42, 0.035, {slide: 1.12}); grain(1500, 0.25, 0.035); break;
      case "night2": note(330, 0.48, 0.04, {slide: 1.2}); grain(1800, 0.35, 0.04); break;
      case "night3": note(349, 0.55, 0.045, {slide: 1.24}); note(523, 0.4, 0.022, {delay: 0.16}); break;
      case "mature": note(392, 0.8, 0.052, {slide: 1.12}); note(587, 0.7, 0.028, {delay: 0.12}); break;
      case "sprout": grain(1300, 0.35, 0.045); note(440, 0.55, 0.043, {slide: 1.3}); break;
      case "bud": note(523, 0.57, 0.041, {slide: 1.08}); note(659, 0.4, 0.018, {delay: 0.12}); break;
      case "bloom": note(587, 0.9, 0.068, {slide: 1.06}); note(880, 0.75, 0.034, {delay: 0.17}); break;
      case "wilt": grain(750, 0.52, 0.05); note(392, 0.85, 0.042, {slide: 0.58}); break;
      case "release": grain(2100, 0.75, 0.075); for (let i = 0; i < 3; i++) note(523 + i * 120, 0.55, 0.036, {delay: i * 0.13, slide: 1.16}); break;
      case "fall": grain(480, 0.67, 0.065); note(260, 0.7, 0.03, {slide: 0.52}); break;
      case "end": grain(360, 0.7, 0.045); note(196, 1.2, 0.032, {slide: 0.55}); break;
      case "dawn": note(440, 0.55, 0.022, {slide: 1.15}); break;
      case "dusk": note(330, 0.65, 0.022, {slide: 0.78}); break;
    }
    return true;
  }
  function enqueue(kind, pan = 0, strength = 1) {
    if (kind && pendingCues.length < 12) pendingCues.push({kind, pan, strength});
  }
  function update(state) {
    if (!enabled || !context || !state) return;
    const phase = state.observed?.phase;
    const pan = Math.max(-0.7, Math.min(0.7, (state.observed?.x || 0) / 430));
    const previewStage = document.getElementById("preview-stage")?.value;
    if (state.preview && previewStage !== previousPreviewStage) {
      pendingCues = [];
      const stageSounds = ["settle", "emerge", "hook", "drift", "attach", "night1", "night2", "night3", "sprout", "bud", "bloom", "wilt", "release", "wilt", "fall", state.observed?.phase === "dead" ? "end" : "settle"];
      const sound = stageSounds[Number(previewStage)];
      if (sound) cue(sound, pan, 1, true);
    }
    previousPreviewStage = previewStage;
    if (!state.preview) {
      const phaseSounds = { emerging: "emerge", hook: "hook", drifting: "drift", attaching: "attach", juvenile: "young", adult: "mature", reproduce: "release", withering: "wilt", falling: "fall", soil: "settle", dead: "end" };
      const observedId = state.observed?.id;
      const ordered = [...state.seeds].sort((a, b) => Number(b.id === observedId) - Number(a.id === observedId));
      const nextSeeds = new Map();
      for (const seed of ordered) {
        const old = previousSeeds.get(seed.id);
        nextSeeds.set(seed.id, seed);
        const position = Math.max(-0.7, Math.min(0.7, seed.x / 430));
        const strength = seed.id === observedId ? 1 : 0.48;
        let sound;
        if (!old) sound = seed.generation > 0 ? "drift" : undefined;
        else if (seed.phase !== old.phase) sound = phaseSounds[seed.phase];
        else if (seed.phase === "juvenile" && seed.nights > old.nights) sound = ["", "night1", "night2", "night3"][seed.nights];
        else if (seed.offspring > old.offspring) sound = "release";
        else if (seed.phase === "adult") {
          if (seed.wilt >= 0.3 && old.wilt < 0.3) sound = "wilt";
          else if (seed.growth >= 0.85 && old.growth < 0.85) sound = "bloom";
          else if (seed.growth >= 0.5 && old.growth < 0.5) sound = "bud";
          else if (seed.growth >= 0.18 && old.growth < 0.18) sound = "sprout";
        }
        enqueue(sound, position, strength);
      }
      previousSeeds = nextSeeds;
      if (previousLight != null) {
        if (state.sunlight >= 0.5 && previousLight < 0.5) enqueue("dawn", 0, 0.6);
        if (state.sunlight < 0.18 && previousLight >= 0.18) enqueue("dusk", 0, 0.6);
      }
      previousLight = state.sunlight;
      if (pendingCues.length && context.currentTime - lastCueAt >= 0.16) {
        const event = pendingCues.shift();
        cue(event.kind, event.pan, event.strength);
      }
    }
    const now = context.currentTime;
    if (now - lastUpdate < 0.08) return;
    lastUpdate = now;
    const wind = Math.max(0, Math.min(1, state.wind));
    const light = Math.max(0, Math.min(1, state.sunlight));
    const flutter = 0.83 + 0.17 * Math.sin(now * (1.4 + wind * 3.8));
    smooth(air.gain.gain, (0.08 + wind * 0.30) * flutter, now);
    smooth(hiss.gain.gain, (0.008 + wind * wind * 0.11) * (1 + 0.2 * Math.sin(now * 5.2)), now);
    smooth(leaves.gain.gain, wind * wind * (0.018 + 0.018 * Math.sin(now * 2.1 + Math.sin(now * 0.7))), now);
    smooth(leaves.filter.frequency, 1600 + wind * 1500, now);
    smooth(air.filter.frequency, 300 + wind * 700, now);
    smooth(hiss.filter.frequency, 850 + wind * 1550, now);
    smooth(motor.source.frequency, 49 + wind * 27, now);
    smooth(harmonic.source.frequency, 98 + wind * 54, now);
    smooth(motor.gain.gain, ((state.observed?.habitat >= 0 ? 0.024 : 0.016) + wind * 0.055) * (0.92 + 0.08 * Math.sin(now * (8 + wind * 12))), now);
    smooth(harmonic.gain.gain, wind * 0.019, now);
    smooth(bloom.gain.gain, phase === "adult" && light > 0.35 ? 0.014 * light : 0, now, 0.45);
    smooth(bloom.source.frequency, 196 + light * 65 + Math.sin(now * 0.5) * 2, now);
    smooth(spatial.pan, pan * 0.5, now);
    smooth(master.gain, volume * 0.9, now);
    const samples = new Float32Array(analyser.fftSize);
    analyser.getFloatTimeDomainData(samples);
    level = Math.sqrt(samples.reduce((sum, sample) => sum + sample * sample, 0) / samples.length) * volume;
    document.getElementById("sound-level")?.style.setProperty("--sound-level", `${Math.round(Math.min(1, level * 14) * 100)}%`);
  }
  window.windSacAudio = {
    async toggle() {
      if (!enabled) {
        start(); await context.resume(); enabled = true;
        master.gain.setValueAtTime(volume * 0.9, context.currentTime);
        chime(660, 0.48, 0.11);
        previousSeeds = new Map(); previousLight = undefined; previousPreviewStage = undefined;
        if (window.__windSacState) update(window.__windSacState);
      } else {
        enabled = false; level = 0; pendingCues = []; smooth(master.gain, 0, context.currentTime, 0.05);
        document.getElementById("sound-level")?.style.setProperty("--sound-level", "0%");
      }
      return enabled;
    },
    setVolume(value) {
      volume = Math.max(0, Math.min(1, Number(value)));
      if (enabled && context) smooth(master.gain, volume * 0.9, context.currentTime);
    },
    update,
    reset() { previousSeeds = new Map(); pendingCues = []; previousLight = undefined; previousPreviewStage = undefined; },
    get enabled() { return enabled; },
    get contextState() { return context?.state || "closed"; },
    get level() { return level; },
    get cueCounts() { return { ...cueCounts }; },
  };
})();
