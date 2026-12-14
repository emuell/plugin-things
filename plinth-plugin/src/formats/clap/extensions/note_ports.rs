use std::marker::PhantomData;

use clap_sys::{ext::note_ports::{clap_note_port_info, clap_plugin_note_ports, CLAP_NOTE_DIALECT_CLAP, CLAP_NOTE_DIALECT_MIDI, CLAP_NOTE_DIALECT_MIDI_MPE}, plugin::clap_plugin};

use crate::{clap::{plugin_instance::PluginInstance, ClapPlugin}, string::copy_str_to_char8};

#[repr(C)]
pub struct NotePorts<P: ClapPlugin> {
    raw: clap_plugin_note_ports,

    _phantom_plugin: PhantomData<P>,
}

impl<P: ClapPlugin> NotePorts<P> {
    pub const fn new() -> Self {
        Self {
            raw: clap_plugin_note_ports {
                count: Some(Self::count),
                get: Some(Self::get),
            },

            _phantom_plugin: PhantomData,
        }
    }

    pub fn as_raw(&self) -> *const clap_plugin_note_ports {
        &self.raw
    }

    // Number of ports, for either input or output
    // [main-thread]
    unsafe extern "C" fn count(_plugin: *const clap_plugin, is_input: bool) -> u32 {
        if (is_input && P::HAS_NOTE_INPUT) || (!is_input && P::HAS_NOTE_OUTPUT) {
            1
        } else {
            0
        }
    }

    // Get info about an audio port.
    // Returns true on success and stores the result into info.
    // [main-thread]
    unsafe extern "C" fn get(
        plugin: *const clap_plugin,
        index: u32,
        is_input: bool,
        info: *mut clap_note_port_info,
    ) -> bool
    {
        let info = unsafe { &mut *info };

        info.id = index;
        info.supported_dialects = CLAP_NOTE_DIALECT_CLAP;
        info.preferred_dialect = CLAP_NOTE_DIALECT_CLAP;
        if is_input && !P::MIDI_CAPABILITIES.is_empty() {
            let midi_dialect = if P::MIDI_CAPABILITIES.mpe() {
                CLAP_NOTE_DIALECT_MIDI_MPE
            } else {
                CLAP_NOTE_DIALECT_MIDI
            };
            info.supported_dialects |= CLAP_NOTE_DIALECT_MIDI | midi_dialect;

            let wrapped_as_auv2 = PluginInstance::with_plugin_instance(plugin, |instance: &mut PluginInstance<P>| {
                instance.wrapped_as_auv2
            });
            // clap-wrapper auto-converts all midi note event's to clap events, which also drops all raw MIDI events 
            // that are needed to handle MPE property. So force using raw MIDI dialects in clap wrapper.
            if wrapped_as_auv2 {
                info.preferred_dialect = midi_dialect;
            }
        }
        copy_str_to_char8("Main", &mut info.name);

        true
    }
}
