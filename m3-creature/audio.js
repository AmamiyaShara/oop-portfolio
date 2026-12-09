/* Original procedural soundscape for the residual-city rooftop. */
(() => {
  let context, master, windGain, windFilter, motor, motorGain, previousPhase, previousPopulation;
  let enabled = false;
  let volume = 0.55;
  let lastUpdate = 0;

  function setSmooth(parameter, value, now, duration = 0.12) {
    parameter.setTargetAtTime(value, now, duration);
  }

  function makeNoise() {
    const length = context.sampleRate * 2;
    const buffer = context.createBuffer(1, length, context.sampleRate);
    const samples = buffer.getChannelData(0);
    // Filtered random air pressure, composed here rather than sampled from a recording.
    let drift = 0;
    for (let i = 0; i < length; i++) {
      drift = (drift + 0.04 * (Math.random() * 2 - 1)) / 1.04;
      samples[i] = drift * 3.5;
    }
    const source = context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    windFilter = context.createBiquadFilter();
    windFilter.type = "lowpass";
    windGain = context.createGain();
    windGain.gain.value = 0;
    source.connect(windFilter).connect(windGain).connect(master);
    source.start();
  }

  function start() {
    if (context) return;
    context = new AudioContext();
    master = context.createGain();
    master.gain.value = 0;
    master.connect(context.destination);
    makeNoise();
    motor = context.createOscillator();
    motor.type = "sine";
    motorGain = context.createGain();
    motorGain.gain.value = 0;
    motor.connect(motorGain).connect(master);
    motor.start();
  }

  function note(frequency, duration, level, type = "sine") {
    if (!enabled || !context) return;
    const now = context.currentTime;
    const oscillator = context.createOscillator();
    const envelope = context.createGain();
    oscillator.type = type;
    oscillator.frequency.setValueAtTime(frequency, now);
    oscillator.frequency.exponentialRampToValueAtTime(frequency * 0.78, now + duration);
    envelope.gain.setValueAtTime(0.0001, now);
    envelope.gain.exponentialRampToValueAtTime(level, now + 0.016);
    envelope.gain.exponentialRampToValueAtTime(0.0001, now + duration);
    oscillator.connect(envelope).connect(master);
    oscillator.start(now);
    oscillator.stop(now + duration + 0.02);
  }

  function update(state) {
    if (!enabled || !context || !state) return;
    const phase = state.observed?.phase;
    if (!state.preview && phase !== previousPhase) {
      if (phase === "attaching") note(980, 0.22, 0.11, "triangle");
      if (phase === "adult") note(440, 0.42, 0.055);
      if (phase === "reproduce") note(670, 0.5, 0.065);
      previousPhase = phase;
    }
    if (!state.preview && previousPopulation != null && state.population > previousPopulation) {
      note(560, 0.4, 0.045);
    }
    previousPopulation = state.population;
    const now = context.currentTime;
    if (now - lastUpdate < 0.08) return;
    lastUpdate = now;
    const wind = Math.max(0, Math.min(1, state.wind));
    const sunlight = Math.max(0, Math.min(1, state.sunlight));
    const attached = state.observed?.habitat >= 0;
    const blooming = phase === "adult" && sunlight > 0.35;
    const gust = 0.88 + 0.12 * Math.sin(now * (1.6 + wind * 2));
    setSmooth(windGain.gain, (0.025 + wind * wind * 0.24) * gust, now);
    setSmooth(windFilter.frequency, 240 + wind * 1250, now);
    setSmooth(motor.frequency, 48 + wind * 22, now);
    setSmooth(motorGain.gain, (attached ? 0.012 : 0.006) + wind * 0.045, now);
    // A faint second harmonic marks a sunlit flowering body, without a looping melody.
    setSmooth(master.gain, volume * (blooming ? 0.78 : 0.65), now);
  }

  window.windSacAudio = {
    async toggle() {
      if (!enabled) {
        start();
        await context.resume();
        enabled = true;
        previousPhase = undefined;
        previousPopulation = undefined;
        if (window.__windSacState) update(window.__windSacState);
      } else {
        enabled = false;
        setSmooth(master.gain, 0, context.currentTime, 0.05);
      }
      return enabled;
    },
    setVolume(value) {
      volume = Math.max(0, Math.min(1, Number(value)));
      if (enabled && window.__windSacState) update(window.__windSacState);
    },
    update,
    reset() { previousPhase = undefined; previousPopulation = undefined; },
    get enabled() { return enabled; },
  };
})();
