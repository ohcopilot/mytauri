#[tauri::command(rename_all = "snake_case")]
pub fn my_custom_command() -> String {
    println!("I was invoked from javascript!");
    "Hello from Rust!".into()
}

#[tauri::command(rename_all = "snake_case")]
pub fn my_custom_command_plus(name: String) -> Result<String, String> {
    println!("{}", format!("Hi {},I was invoked from javascript!", name));
    if name == "zhunn" {
        Ok("Hello from Rust!".to_string())
    } else {
        Err("invalid params".to_string())
    }
}
