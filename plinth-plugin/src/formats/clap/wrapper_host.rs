//! Binding for clap-wrapper's host information extension (`clapwrapper/wrapper_host.h`), which
//! clap-sys does not cover. Every clap-wrapper host provides it.

use std::ffi::{CStr, c_char};

use clap_sys::host::clap_host;

const CLAP_WRAPPER_HOST_INFORMATION: &CStr = c"clap-wrapper.host-information/0";
const CLAP_WRAPPER_HOST_FLAVOR_AUV2: &CStr = c"auv2";

#[repr(C)]
struct ClapWrapperHostInformation {
    get_wrapper_flavor: Option<unsafe extern "C" fn(host: *const clap_host) -> *const c_char>,
    get_underlying_host_name: Option<unsafe extern "C" fn(host: *const clap_host) -> *const c_char>,
}

/// True when the plugin runs inside clap-wrapper's AUv2 wrapper. 
/// Only call this from `init` on: CLAP does not allow querying host extensions before.
pub(super) fn is_wrapped_as_auv2(host: *const clap_host) -> bool {
    let information = unsafe {
        ((*host).get_extension.unwrap())(host, CLAP_WRAPPER_HOST_INFORMATION.as_ptr())
    } as *const ClapWrapperHostInformation;
    if information.is_null() {
        return false;
    }

    let Some(get_wrapper_flavor) = (unsafe { (*information).get_wrapper_flavor }) else {
        return false;
    };
    let flavor = unsafe { get_wrapper_flavor(host) };
    !flavor.is_null() && unsafe { CStr::from_ptr(flavor) } == CLAP_WRAPPER_HOST_FLAVOR_AUV2
}
