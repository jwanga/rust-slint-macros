slint::include_modules!();
use macros::generate_slint_struct;

#[generate_slint_struct]
struct MyStruct {
    int_value: i32,
    string_value: String,

}

fn main() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;

    main_window.run()
}
