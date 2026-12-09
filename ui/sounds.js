// Sons dos alertas do Enquadraê, sintetizados na hora: nenhum arquivo para baixar.
// Usado pela tela de alertas e pelo botão Testar do painel, para soarem iguais.
(() => {
  let audio, echo, lastPlay = 0, custom;

  function context() {
    if (!audio) {
      audio = new AudioContext();
      // Eco curto e baixo: dá ar ao som sem virar sino.
      const delay = audio.createDelay(), back = audio.createGain(), wet = audio.createGain();
      delay.delayTime.value = 0.16; back.gain.value = 0.22; wet.gain.value = 0.18;
      echo = audio.createGain();
      echo.connect(delay).connect(back).connect(delay);
      delay.connect(wet).connect(audio.destination);
    }
    if (audio.state === 'suspended') audio.resume();
    return audio;
  }

  // Uma nota com envelope: ataque rápido e queda exponencial.
  function voice(at, { frequency, type = 'sine', level, decay, attack = 0.008, glide, partial, cutoff = 2600, wet = true }) {
    const osc = audio.createOscillator(), gain = audio.createGain(), filter = audio.createBiquadFilter();
    osc.type = type;
    osc.frequency.setValueAtTime(frequency, at);
    if (glide) osc.frequency.exponentialRampToValueAtTime(frequency * glide, at + decay * 0.6);
    filter.type = 'lowpass'; filter.frequency.value = cutoff;
    gain.gain.setValueAtTime(0.0001, at);
    gain.gain.linearRampToValueAtTime(level, at + attack);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + decay);
    osc.connect(gain).connect(filter);
    filter.connect(audio.destination);
    if (wet) filter.connect(echo);
    if (partial) {
      const shine = audio.createOscillator(), shineGain = audio.createGain();
      shine.frequency.value = frequency * partial;
      shineGain.gain.setValueAtTime(level * 0.2, at);
      shineGain.gain.exponentialRampToValueAtTime(0.0001, at + Math.min(decay, 0.25));
      shine.connect(shineGain).connect(gain);
      shine.start(at); shine.stop(at + decay);
    }
    osc.start(at); osc.stop(at + decay + 0.05);
  }

  const note = (base, step) => base * Math.pow(2, step / 12);
  // Eventos maiores ganham mais notas, nunca mais volume.
  const motifs = { follow:[0], points:[0], bits:[0], notice:[0], info:[0], sub:[0, 5], gift:[0, 5, 12], raid:[-5, 0, 5] };

  const kinds = {
    kalimba: (at, steps, level) => steps.forEach((step, i) =>
      voice(at + i * 0.11, { frequency:note(587.33, step), level, decay:0.9, partial:3.01, cutoff:2400 })),
    moeda: (at, steps, level) => steps.forEach((step, i) => {
      voice(at + i * 0.09, { frequency:note(987.77, step), type:'triangle', level:level * 0.9, decay:0.12, wet:false });
      voice(at + i * 0.09 + 0.07, { frequency:note(1318.51, step), type:'triangle', level:level * 0.9, decay:0.45, wet:false });
    }),
    sino: (at, steps, level) => steps.forEach((step, i) => {
      const base = note(880, step);
      voice(at + i * 0.16, { frequency:base, level, decay:2.2, partial:2.76, cutoff:3600 });
      voice(at + i * 0.16, { frequency:base * 1.5, level:level * 0.25, decay:1.4 });
    }),
    bolha: (at, steps, level) => steps.forEach((step, i) =>
      voice(at + i * 0.1, { frequency:note(420, step), level:level * 1.1, decay:0.22, glide:2.4, attack:0.004, wet:false })),
    digital: (at, steps, level) => steps.forEach((step, i) => {
      voice(at + i * 0.08, { frequency:note(1046.5, step), type:'square', level:level * 0.35, decay:0.07, cutoff:3200, wet:false });
      voice(at + i * 0.08 + 0.08, { frequency:note(1567.98, step), type:'square', level:level * 0.35, decay:0.1, cutoff:3200, wet:false });
    }),
  };

  /** kind: one of kinds or "custom"; volume 0–100; file: data URL of the person's own sound. */
  function play(kind, tone, volume = 70, file, preview = false) {
    const scale = Math.max(0, Math.min(100, volume)) / 100;
    if (!scale) return;
    if (kind === 'custom') {
      if (!file) return;
      if (!custom || custom.src !== file) custom = new Audio(file);
      custom.volume = scale;
      custom.currentTime = 0;
      custom.play().catch(() => {});
      return;
    }
    try {
      context();
      // Muitos alertas seguidos: toca uma nota só e mais baixo.
      // A prévia do painel sempre toca inteira, no volume escolhido.
      const now = audio.currentTime, busy = !preview && now - lastPlay < 2.5;
      if (!preview) lastPlay = now;
      const motif = motifs[tone] || [0];
      const steps = busy ? [motif[motif.length - 1]] : motif;
      (kinds[kind] || kinds.kalimba)(now + 0.02, steps, (busy ? 0.05 : 0.1) * scale);
    } catch {}
  }

  window.EnquadraeSounds = { play, kinds:Object.keys(kinds) };
})();
