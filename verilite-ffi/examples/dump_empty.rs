fn main() {
    let s = verilite_ffi::Session::create();
    println!("{}", s.project_to_json().expect("json"));
}
