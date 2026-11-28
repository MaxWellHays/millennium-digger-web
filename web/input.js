// Gamepad (standard mapping) and vibration for the game.
miniquad_add_plugin({
    register_plugin: function (importObject) {
        // Bits: 1 left, 2 right, 4 up, 8 down, 16 fire, 32 start/menu.
        importObject.env.md_gamepad_state = function () {
            const pads = navigator.getGamepads ? navigator.getGamepads() : [];
            let bits = 0;
            for (const p of pads) {
                if (!p || !p.connected) continue;
                const b = (i) => p.buttons[i] && p.buttons[i].pressed;
                const ax = p.axes[0] || 0, ay = p.axes[1] || 0;
                if (b(14) || ax < -0.5) bits |= 1;
                if (b(15) || ax > 0.5) bits |= 2;
                if (b(12) || ay < -0.5) bits |= 4;
                if (b(13) || ay > 0.5) bits |= 8;
                if (b(0) || b(1) || b(2) || b(3) || b(5) || b(7)) bits |= 16;
                if (b(9) || b(8)) bits |= 32;
            }
            return bits;
        };
        importObject.env.md_vibrate = function (ms) {
            try { if (navigator.vibrate) navigator.vibrate(ms); } catch (e) { }
        };
    },
    name: "md_input",
    version: 1,
});
