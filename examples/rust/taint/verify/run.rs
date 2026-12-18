// Runs the case named by CASE (../trace.py sets it, and marks each outside input); a value handed to the foreign
// function zq_ffi is printed as `hit ffi <text>` for the trace to read.
use std::ffi::CStr;
use std::os::raw::c_char;
use tnt::cases;

#[no_mangle]
pub extern "C" fn zq_ffi(p: *const c_char) {
    println!("hit ffi {}", unsafe { CStr::from_ptr(p) }.to_string_lossy());
}

fn main() {
    match std::env::var("CASE").unwrap().as_str() {
        "tainted_env_exec" => cases::tainted_env_exec(),
        "tainted_env_path" => cases::tainted_env_path(),
        "tainted_env_delete" => cases::tainted_env_delete(),
        "tainted_args_exec" => cases::tainted_args_exec(),
        "tainted_args_loop" => cases::tainted_args_loop(),
        "tainted_args_closure" => cases::tainted_args_closure(),
        "tainted_stdin_shell" => cases::tainted_stdin_shell(),
        "tainted_stdin_lines" => cases::tainted_stdin_lines(),
        "tainted_file_exec" => cases::tainted_file_exec(),
        "tainted_file_buffer" => cases::tainted_file_buffer(),
        "tainted_net_exec" => cases::tainted_net_exec(),
        "tainted_env_request" => cases::tainted_env_request(),
        "tainted_helper" => cases::tainted_helper(),
        "tainted_helper_sink" => cases::tainted_helper_sink(),
        "tainted_try" => cases::tainted_try(),
        "tainted_field" => cases::tainted_field(),
        "tainted_vec" => cases::tainted_vec(),
        "tainted_builder" => cases::tainted_builder(),
        "tainted_option" => cases::tainted_option(),
        "tainted_ffi" => cases::tainted_ffi(),
        "clean_const" => cases::clean_const(),
        "clean_parse" => cases::clean_parse(),
        "clean_parse_typed" => cases::clean_parse_typed(),
        "clean_len" => cases::clean_len(),
        "clean_equals" => cases::clean_equals(),
        "clean_other_arg" => cases::clean_other_arg(),
        "clean_helper_drop" => cases::clean_helper_drop(),
        "clean_stdout" => cases::clean_stdout(),
        "clean_body" => cases::clean_body(),
        "clean_field_other" => cases::clean_field_other(),
        other => panic!("no case {other}"),
    }
}
