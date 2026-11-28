// Tiny miniquad plugin: key/value persistence in localStorage for the game.
miniquad_add_plugin({
    register_plugin: function (importObject) {
        const decoder = new TextDecoder();
        const encoder = new TextEncoder();
        const str = (ptr, len) => decoder.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        importObject.env.md_storage_set = function (kp, kl, vp, vl) {
            try { localStorage.setItem("md:" + str(kp, kl), str(vp, vl)); } catch (e) { }
        };
        importObject.env.md_storage_len = function (kp, kl) {
            try {
                const v = localStorage.getItem("md:" + str(kp, kl));
                return v === null ? -1 : encoder.encode(v).length;
            } catch (e) { return -1; }
        };
        importObject.env.md_storage_get = function (kp, kl, dst) {
            try {
                const v = localStorage.getItem("md:" + str(kp, kl));
                if (v !== null) {
                    const bytes = encoder.encode(v);
                    new Uint8Array(wasm_memory.buffer, dst, bytes.length).set(bytes);
                }
            } catch (e) { }
        };
    },
    name: "md_storage",
    version: 1,
});
