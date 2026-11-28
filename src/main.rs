use eframe::egui;

mod logic;

#[derive(Default)]
struct MyApp
{
    input: String,
    result: String,
}

impl eframe::App for MyApp
{
    fn ui
    (
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    )
    {
        egui::CentralPanel::default().show(ui, |ui|
        {
            ui.add_sized
            (
                [ui.available_width(), 50.0],
                egui::TextEdit::singleline(&mut self.input)
                    .align(egui::Align2::CENTER_CENTER)
                    .font(egui::FontId::monospace(28.0)),
            );
            ui.add_sized
            (
                [ui.available_width(), 50.0],
                egui::TextEdit::singleline(&mut self.result)
                    .interactive(false)
                    .align(egui::Align2::LEFT_CENTER)
                    .font(egui::FontId::monospace(28.0)),
            );

            ui.separator();

            egui::Grid::new("calculator_buttons")
                .num_columns(4)
                .spacing([5.0, 5.0])
                .show(ui, |ui|
                {
                    let buttons =
                    [
                        "7", "8", "9", "/",
                        "4", "5", "6", "*",
                        "1", "2", "3", "-",
                        "C", "0", "=", "+",
                    ];

                    for (i, button) in buttons.iter().enumerate()
                    {
                        if ui.add_sized([60.0, 50.0], egui::Button::new(*button)).clicked()
                        {
                            match *button
                            {
                                "C" =>
                                {
                                    self.input.clear();
                                    self.result.clear();
                                },

                                "=" =>
                                {
                                    self.result = match logic::evaluate(&self.input)
                                    {
                                        Ok(value) => format!("={}", value),
                                        Err(_) => "Error".to_string(),
                                    };
                                }

                                _ => self.input.push_str(button),
                            }
                        }

                        if (i + 1) % 4 == 0
                        {
                            ui.end_row();
                        }
                    }
                });
        });
    }
}

fn main() -> Result<(), eframe::Error>
{
    let options = eframe::NativeOptions
    {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([280.0, 350.0])
            .with_min_inner_size([280.0, 350.0]),
        ..Default::default()
    };

    eframe::run_native
    (
        "Simple Rust Calculator",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}
