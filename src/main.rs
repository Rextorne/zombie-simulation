use macroquad::prelude::*;
use macroquad::ui::{hash, root_ui, widgets};

use crate::grid::{Cell, Playground};

mod grid;

#[macroquad::main("Zombie Simulation")]
async fn main() {
    let mut grid_width = 50.0f32;
    let mut grid_height = 50.0f32;
    let mut population = 0.6;
    let mut update_delay = 0.1;
    let mut active = true;
    let mut game = Playground::new(grid_width as usize, grid_height as usize);

    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    macroquad::rand::srand(seed);

    game.init(population);

    let mut last_update = get_time();

    loop {
        clear_background(Color::from_rgba(15, 15, 18, 255));

        let ui_width = 300.0;
        let available_width = screen_width() - ui_width;
        let available_height = screen_height();

        let w = game.width;
        let h = game.height;

        let cell_width = available_width / w as f32;
        let cell_height = available_height / h as f32;
        let cell_size = cell_width.min(cell_height);

        let offset_x = ui_width + (available_width - w as f32 * cell_size) / 2.0;
        let offset_y = (available_height - h as f32 * cell_size) / 2.0;

        for y in 0..h {
            for x in 0..w {
                let cell = game.get(x, y);

                let color = match cell {
                    Cell::Empty => Color::from_rgba(30, 30, 35, 255),
                    Cell::Human => GREEN,
                    Cell::Zombie => RED,
                };

                draw_rectangle(
                    offset_x + x as f32 * cell_size,
                    offset_y + y as f32 * cell_size,
                    cell_size - 1.0,
                    cell_size - 1.0,
                    color,
                );
            }
        }

        if active && get_time() - last_update > update_delay as f64 {
            active = game.step();
            last_update = get_time();
        }

        widgets::Window::new(hash!(), vec2(10.0, 10.0), vec2(280.0, 260.0))
            .label("Settings")
            .ui(&mut *root_ui(), |ui| {
                ui.slider(hash!(), "Grid Width", 10.0f32..1000.0f32, &mut grid_width);
                ui.slider(hash!(), "Grid Height", 10.0f32..1000.0f32, &mut grid_height);
                ui.slider(hash!(), "Density", 0.1f32..0.9f32, &mut population);
                ui.slider(hash!(), "Delay", 0.001f32..0.3f32, &mut update_delay);
                if ui.button(None, "Restart") {
                    game = Playground::new(grid_width as usize, grid_height as usize);
                    game.init(population);
                    active = true;
                }
            });

        if !active {
            let percolation = game.check_percolation();
            let (text, color) = if percolation {
                ("PERCOLATION REACHED!", RED)
            } else {
                ("NO PERCOLATION!", GREEN)
            };

            draw_rectangle(ui_width, 0.0, available_width, 60.0, Color::from_rgba(10, 10, 15, 220));
            draw_rectangle(ui_width, 58.0, available_width, 2.0, color);
            draw_text(text, ui_width + 20.0, 38.0, 26.0, color);
        }

        next_frame().await;
    }
}
