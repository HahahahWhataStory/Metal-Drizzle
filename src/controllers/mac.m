#import <GameController/GameController.h>

// Same layout and button order as State in controllers.rs.
typedef struct {
    uint16_t buttons;
    uint8_t triggers[2];
    int16_t left[2], right[2];
} PadState;

enum { Slots = 4 };
// A controller keeps its slot while it is connected.
static GCController *pads[Slots];

static int slot_of(GCController *pad) {
    for (int i = 0; i < Slots; ++i)
        if (pads[i] == pad) return i;
    return -1;
}

void md_find(void) {
    @autoreleasepool {
        NSArray<GCController *> *controllers = GCController.controllers;
        for (int i = 0; i < Slots; ++i)
            if (pads[i] && ![controllers containsObject:pads[i]]) pads[i] = nil;
        for (GCController *pad in controllers) {
            if (!pad.extendedGamepad || slot_of(pad) >= 0) continue;
            int empty = slot_of(nil);
            if (empty >= 0) pads[empty] = pad;
        }
    }
}

bool md_read(uint32_t slot, PadState *out) {
    @autoreleasepool {
        GCExtendedGamepad *g = slot < Slots ? pads[slot].extendedGamepad : nil;
        if (!g) return false;
        GCControllerButtonInput *buttons[] = {
            g.dpad.up, g.dpad.down, g.dpad.left, g.dpad.right,
            g.buttonMenu, g.buttonOptions, g.leftThumbstickButton, g.rightThumbstickButton,
            g.leftShoulder, g.rightShoulder, nil, nil,
            g.buttonA, g.buttonB, g.buttonX, g.buttonY
        };
        for (int i = 0; i < 16; ++i)
            if (buttons[i].pressed) out->buttons |= 1u << i;
        out->triggers[0] = g.leftTrigger.value * 255;
        out->triggers[1] = g.rightTrigger.value * 255;
        out->left[0] = g.leftThumbstick.xAxis.value * 32767;
        out->left[1] = g.leftThumbstick.yAxis.value * 32767;
        out->right[0] = g.rightThumbstick.xAxis.value * 32767;
        out->right[1] = g.rightThumbstick.yAxis.value * 32767;
        return true;
    }
}
