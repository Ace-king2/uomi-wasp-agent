use std::ffi::CStr;

extern "C" {
    fn host_read_input() -> *const u8;
    fn host_call_ai_service(model_id: i32, input_ptr: *const u8, input_len: usize) -> *const u8;
    fn host_save_output(output_ptr: *const u8, output_len: usize);
    fn host_log(msg_ptr: *const u8, msg_len: usize);
}

pub fn log(message: &str) {
    unsafe {
        host_log(message.as_ptr(), message.len());
    }
}

pub fn read_input() -> Vec<u8> {
    unsafe {
        let ptr = host_read_input();
        let c_str = CStr::from_ptr(ptr as *const i8);
        c_str.to_bytes().to_vec()
    }
}

pub fn call_ai_service(model_id: i32, input: Vec<u8>) -> Vec<u8> {
    unsafe {
        let result_ptr = host_call_ai_service(model_id, input.as_ptr(), input.len());
        let c_str = CStr::from_ptr(result_ptr as *const i8);
        c_str.to_bytes().to_vec()
    }
}

pub fn save_output(output: &[u8]) {
    unsafe {
        host_save_output(output.as_ptr(), output.len());
    }
}
