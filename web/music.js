// miniquad plugin: streams the game's live MIDI synthesis (src/music.rs) to
// Web Audio. The audio callback asks Rust for samples via md_music_render.
miniquad_add_plugin({
    register_plugin: function (importObject) {
        let ctx = null;
        importObject.env.md_music_start = function (rate) {
            if (ctx) return;
            const AC = window.AudioContext || window.webkitAudioContext;
            if (!AC) return;
            try { ctx = new AC({ sampleRate: rate }); } catch (e) { ctx = new AC(); }
            const node = ctx.createScriptProcessor(2048, 0, 2);
            node.onaudioprocess = function (e) {
                const n = e.outputBuffer.length;
                const left = e.outputBuffer.getChannelData(0);
                const right = e.outputBuffer.getChannelData(1);
                const ptr = wasm_exports.md_music_render(n);
                if (!ptr) { left.fill(0); right.fill(0); return; }
                const buf = new Float32Array(wasm_memory.buffer, ptr, n * 2);
                for (let i = 0; i < n; i++) { left[i] = buf[2 * i]; right[i] = buf[2 * i + 1]; }
            };
            node.connect(ctx.destination);
            // Browsers only allow audio after a user gesture.
            const resume = () => { if (ctx.state !== "running") ctx.resume(); };
            ["touchstart", "touchend", "mousedown", "keydown"].forEach(ev =>
                window.addEventListener(ev, resume, { passive: true }));
            document.addEventListener("visibilitychange", () => {
                if (document.hidden) ctx.suspend(); else resume();
            });
            resume();
        };
        importObject.env.md_music_sample_rate = function () {
            return ctx ? ctx.sampleRate : 44100;
        };
    },
    name: "md_music",
    version: 1,
});
