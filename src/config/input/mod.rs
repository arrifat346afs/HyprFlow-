use std::io;

use super::options::{LiveOptions, OptionValue};

#[derive(Clone, Copy)]
pub enum InputKind {
    Text,
    Integer(f32, f32),
    Number(f32, f32),
    Boolean,
    Choice(&'static [(&'static str, &'static str)], bool),
}

pub struct InputSetting {
    pub key: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub group: &'static str,
    pub kind: InputKind,
}

pub const SETTINGS: &[InputSetting] = &[
    InputSetting {
        key: "input.kb_layout",
        label: "Keyboard layouts",
        hint: "XKB names, e.g. us or us,bd",
        group: "Keyboard",
        kind: InputKind::Text,
    },
    InputSetting {
        key: "input.kb_model",
        label: "Keyboard model",
        hint: "XKB model; leave empty for the default",
        group: "Keyboard",
        kind: InputKind::Text,
    },
    InputSetting {
        key: "input.kb_variant",
        label: "Keyboard variants",
        hint: "XKB variants, in the same order as layouts",
        group: "Keyboard",
        kind: InputKind::Text,
    },
    InputSetting {
        key: "input.kb_options",
        label: "Keyboard options",
        hint: "For example, grp:alt_shift_toggle",
        group: "Keyboard",
        kind: InputKind::Text,
    },
    InputSetting {
        key: "input.repeat_rate",
        label: "Repeat rate",
        hint: "Repeats per second (0–200)",
        group: "Keyboard",
        kind: InputKind::Integer(0., 200.),
    },
    InputSetting {
        key: "input.repeat_delay",
        label: "Repeat delay",
        hint: "Milliseconds before repetition starts (0–2000)",
        group: "Keyboard",
        kind: InputKind::Integer(0., 2000.),
    },
    InputSetting {
        key: "input.numlock_by_default",
        label: "Num Lock by default",
        hint: "Enable Num Lock when a keyboard is initialized",
        group: "Keyboard",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.sensitivity",
        label: "Mouse sensitivity",
        hint: "Pointer speed adjustment (−1 to 1)",
        group: "Mouse",
        kind: InputKind::Number(-1., 1.),
    },
    InputSetting {
        key: "input.accel_profile",
        label: "Pointer acceleration",
        hint: "Select the libinput acceleration profile",
        group: "Mouse",
        kind: InputKind::Choice(
            &[
                ("", "Device default"),
                ("flat", "Flat"),
                ("adaptive", "Adaptive"),
                ("custom", "Custom (existing points)"),
            ],
            false,
        ),
    },
    InputSetting {
        key: "input.follow_mouse",
        label: "Focus follows mouse",
        hint: "Choose how pointer movement and clicking affect keyboard focus",
        group: "Mouse",
        kind: InputKind::Choice(
            &[
                ("0", "Click to focus"),
                ("1", "Focus on hover"),
                ("2", "Separate pointer; click to focus"),
                ("3", "Separate pointer and keyboard focus"),
            ],
            true,
        ),
    },
    InputSetting {
        key: "input.mouse_refocus",
        label: "Refocus on window crossing",
        hint: "Used with focus on hover",
        group: "Mouse",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.natural_scroll",
        label: "Mouse natural scrolling",
        hint: "Invert scrolling for external mice",
        group: "Mouse",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.scroll_factor",
        label: "Mouse scroll speed",
        hint: "Scroll multiplier (0–100); touchpads have a separate setting",
        group: "Mouse",
        kind: InputKind::Number(0., 100.),
    },
    InputSetting {
        key: "input.left_handed",
        label: "Left-handed mouse",
        hint: "Swap the primary and secondary mouse buttons",
        group: "Mouse",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.swallow_focus_click",
        label: "Consume focus click",
        hint: "Focus an unfocused window without forwarding the first click",
        group: "Mouse",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.disable_while_typing",
        label: "Disable while typing",
        hint: "Prevent accidental touchpad input while typing",
        group: "Touchpad",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.natural_scroll",
        label: "Touchpad natural scrolling",
        hint: "Invert the touchpad's scrolling direction",
        group: "Touchpad",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.tap-to-click",
        label: "Tap to click",
        hint: "Tap the touchpad to click",
        group: "Touchpad",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.clickfinger_behavior",
        label: "Click by finger count",
        hint: "Use the number of fingers instead of button areas",
        group: "Touchpad",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.tap_button_map",
        label: "Tap button mapping",
        hint: "Buttons produced by one-, two-, and three-finger taps",
        group: "Touchpad",
        kind: InputKind::Choice(
            &[
                ("", "Device default"),
                ("lrm", "Left / right / middle"),
                ("lmr", "Left / middle / right"),
            ],
            false,
        ),
    },
    InputSetting {
        key: "input.touchpad.middle_button_emulation",
        label: "Middle button emulation",
        hint: "Emulate a middle click by pressing both buttons",
        group: "Touchpad",
        kind: InputKind::Boolean,
    },
    InputSetting {
        key: "input.touchpad.drag_lock",
        label: "Drag lock",
        hint: "Control how a tap-and-drag gesture remains active",
        group: "Touchpad",
        kind: InputKind::Choice(
            &[
                ("0", "Disabled"),
                ("1", "Timeout"),
                ("2", "Until the next tap"),
            ],
            true,
        ),
    },
    InputSetting {
        key: "input.touchpad.scroll_factor",
        label: "Touchpad scroll speed",
        hint: "Touchpad scroll multiplier (0–100)",
        group: "Touchpad",
        kind: InputKind::Number(0., 100.),
    },
];

impl InputSetting {
    pub fn parse(&self, text: &str) -> io::Result<OptionValue> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid value for {}. {}", self.label, self.hint),
            )
        };
        match self.kind {
            InputKind::Text => {
                if text.chars().any(char::is_control) {
                    return Err(invalid());
                }
                Ok(OptionValue::Text(text.trim().to_owned()))
            }
            InputKind::Integer(min, max) | InputKind::Number(min, max) => {
                let value = text.trim().parse::<f32>().map_err(|_| invalid())?;
                if !value.is_finite()
                    || !(min..=max).contains(&value)
                    || (matches!(self.kind, InputKind::Integer(..)) && value.fract() != 0.)
                {
                    return Err(invalid());
                }
                Ok(OptionValue::Number(value))
            }
            InputKind::Choice(choices, numeric) => {
                if !choices.iter().any(|(value, _)| *value == text) {
                    return Err(invalid());
                }
                if numeric {
                    Ok(OptionValue::Number(text.parse().map_err(|_| invalid())?))
                } else {
                    Ok(OptionValue::Text(text.to_owned()))
                }
            }
            InputKind::Boolean => match text {
                "true" => Ok(OptionValue::Boolean(true)),
                "false" => Ok(OptionValue::Boolean(false)),
                _ => Err(invalid()),
            },
        }
    }
}

pub fn load() -> io::Result<Vec<OptionValue>> {
    let keys = SETTINGS
        .iter()
        .map(|setting| setting.key)
        .collect::<Vec<_>>();
    let values = LiveOptions::load(&keys)?;
    SETTINGS
        .iter()
        .map(|setting| match setting.kind {
            InputKind::Boolean => values.boolean(setting.key).map(OptionValue::Boolean),
            InputKind::Text | InputKind::Choice(_, false) => {
                values.text(setting.key).map(OptionValue::Text)
            }
            _ => values.number(setting.key).map(OptionValue::Number),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_input_without_changing_settings() {
        let rate = SETTINGS
            .iter()
            .find(|setting| setting.key == "input.repeat_rate")
            .unwrap();
        assert_eq!(rate.parse("35").unwrap(), OptionValue::Number(35.));
        for value in ["-1", "201", "3.5", "NaN", "inf", "35; os.execute('bad')"] {
            assert!(rate.parse(value).is_err(), "{value}");
        }
        let sensitivity = SETTINGS
            .iter()
            .find(|setting| setting.key == "input.sensitivity")
            .unwrap();
        assert_eq!(
            sensitivity.parse("-0.5").unwrap(),
            OptionValue::Number(-0.5)
        );
        assert!(sensitivity.parse("2").is_err());
        let focus = SETTINGS
            .iter()
            .find(|setting| setting.key == "input.follow_mouse")
            .unwrap();
        assert!(focus.parse("4").is_err());
        let layouts = &SETTINGS[0];
        assert_eq!(
            layouts.parse("us,bd").unwrap(),
            OptionValue::Text("us,bd".into())
        );
        assert!(layouts.parse("us\n").is_err());
    }
}
