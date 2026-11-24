use verilite_tests::fixture::{pass_through_project, write_fixture};

fn main() {
    let project = pass_through_project();
    write_fixture("Input", "pass_through", &project);
    write_fixture("Output", "pass_through", &project);
}
