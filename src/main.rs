slint::include_modules!();
use unicode_segmentation::UnicodeSegmentation;
use slint::{ModelRc, VecModel};
use slint::SharedString;
use std::{fs, vec};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new().unwrap();

    let emojis_str: String = match fs::read_to_string(".config/emojis") {
        Ok(x) => x.to_string(),
        _ => "FILE .config/emojis IS INVALID".to_string(),
    };

    ////////

    let groups = emojis_str.split("\n");
    {
        let mut model_model: Vec<ModelRc<slint::SharedString>> = vec![];
        for group_str in groups {
            if group_str.is_empty() {
                continue;
            }

            let chars: Vec<String> = UnicodeSegmentation::graphemes(group_str, true).map(|g| g.to_string()).collect();
            let string_vec: Vec<SharedString> = chars
            .iter()
            .map(|c| c.into())  // char -> String -> SharedString
            .collect();

            let model = ModelRc::new(VecModel::from(string_vec));
            model_model.push(model);
        }
        ui.set_emojis(ModelRc::new(VecModel::from(model_model)));
    }
    
    let ui_handle = ui.as_weak();
    ui.on_app_exit(move || {
        let ui = ui_handle.unwrap();
        ui.hide().unwrap();
        thread::sleep(Duration::from_secs(5));
    });

    ui.run()

}