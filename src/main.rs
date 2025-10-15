use eframe::egui;

struct PackingApp {
    total_space: f64,
    s_size: f64,
    t_size: f64,
    s_per_group: usize,
    t_per_group: usize,
    fill_extra_s: bool,
    calculator_input: String,
    calculator_result: String,
}

impl Default for PackingApp {
    fn default() -> Self {
        Self {
            total_space: 1276.0,
            s_size: 0.5,
            t_size: 0.9,
            s_per_group: 3,
            t_per_group: 6,
            fill_extra_s: true,
            calculator_input: String::new(),
            calculator_result: String::new(),
        }
    }
}

impl eframe::App for PackingApp {
    // fn name(&self) -> &str {
    //     "Optimal Space Filler"
    // }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Optimal s/t Filler");

            ui.horizontal(|ui| {
                ui.label("Total space:");
                ui.add(egui::DragValue::new(&mut self.total_space).speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.label("t size:");
                ui.add(egui::DragValue::new(&mut self.t_size).speed(0.1));
                ui.label("t per group:");
                ui.add(egui::DragValue::new(&mut self.t_per_group));
            });
            ui.horizontal(|ui| {
                ui.label("s size:");
                ui.add(egui::DragValue::new(&mut self.s_size).speed(0.1));
                ui.label("s per group:");
                ui.add(egui::DragValue::new(&mut self.s_per_group));
            });
            ui.checkbox(&mut self.fill_extra_s, "Fill remaining space with s");

            let group_space =
                self.t_size * self.t_per_group as f64 + self.s_size * self.s_per_group as f64;
            let groups = (self.total_space / group_space).floor() as usize;

            let used_by_groups = groups as f64 * group_space;
            let leftover = self.total_space - used_by_groups;

            let t_total = groups * self.t_per_group;
            let s_total = groups * self.s_per_group;

            let (final_s_total, final_used, final_left) = if self.fill_extra_s {
                let extra_s = (leftover / self.s_size).floor() as usize;
                let used = used_by_groups + extra_s as f64 * self.s_size;
                (s_total + extra_s, used, self.total_space - used)
            } else {
                (s_total, used_by_groups, leftover)
            };

            ui.separator();

            ui.label(format!("Number of full groups: {groups}"));
            ui.label(format!("t: {t_total}"));
            ui.label(format!("s: {s_total}"));
            if self.fill_extra_s {
                ui.label(format!(
                    "Extra s from leftover space: {}",
                    final_s_total - s_total
                ));
            }
            ui.label(format!("Total s: {}", final_s_total));
            ui.label(format!("Space used: {:.2}", final_used));
            ui.label(format!("Space left: {:.2}", final_left));
            ui.separator();
            ui.heading("Calculator");

            ui.horizontal(|ui| {
                ui.label("Enter expression:");
                let response = ui.text_edit_singleline(&mut self.calculator_input);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    || response.changed()
                {
                    // Evaluate only when Enter pressed or the text changes for instant feedback
                    match meval::eval_str(&self.calculator_input) {
                        Ok(val) => self.calculator_result = format!("{}", val),
                        Err(e) => self.calculator_result = format!("Error: {}", e),
                    }
                }
            });
            ui.label(format!("Result: {}", self.calculator_result));
        });
    }
}

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Optimal Space Filler",
        native_options,
        Box::new(|_cc| Ok(Box::new(PackingApp::default()))),
    );
}
