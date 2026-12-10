use macroquad::prelude::*;

const NAVY: Color = Color::new(0.035, 0.075, 0.16, 1.0);
const PANEL: Color = Color::new(0.07, 0.13, 0.24, 1.0);
const GOLD: Color = Color::new(0.91, 0.70, 0.30, 1.0);
const BLUE: Color = Color::new(0.12, 0.43, 0.82, 1.0);
const RED: Color = Color::new(0.76, 0.19, 0.20, 1.0);
const CREAM: Color = Color::new(0.96, 0.93, 0.84, 1.0);

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Home,
    Setup,
    Battlefield,
    Guide,
    Settings,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Salpakan".to_owned(),
        window_width: 480,
        window_height: 854,
        high_dpi: true,
        fullscreen: false,
        ..Default::default()
    }
}

fn panel(x: f32, y: f32, w: f32, h: f32, fill: Color) {
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, GOLD);
}

fn button(label: &str, x: f32, y: f32, w: f32, h: f32, fill: Color) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    draw_rectangle(x, y, w, h, if hovered { GOLD } else { fill });
    draw_rectangle_lines(x, y, w, h, 2.0, GOLD);
    let font_size = (h * 0.34).clamp(16.0, 25.0);
    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text(
        label,
        x + (w - dims.width) / 2.0,
        y + (h + dims.height) / 2.0 - 3.0,
        font_size,
        if hovered { NAVY } else { CREAM },
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn header(title: &str) {
    let w = screen_width();
    panel(14.0, 18.0, w - 28.0, 64.0, PANEL);
    let size = 30.0;
    let dims = measure_text(title, None, size as u16, 1.0);
    draw_text(title, (w - dims.width) / 2.0, 60.0, size, GOLD);
}

fn home() -> Screen {
    let w = screen_width();
    let h = screen_height();
    draw_text("GAME OF THE GENERALS", 0.0, h * 0.16, 18.0, CREAM);
    let title = "SALPAKAN";
    let dims = measure_text(title, None, 54, 1.0);
    draw_text(title, (w - dims.width) / 2.0, h * 0.25, 54.0, GOLD);
    draw_text("STRATEGY  •  DECEPTION  •  VICTORY", 0.0, h * 0.30, 13.0, CREAM);

    let bw = w * 0.78;
    let bx = (w - bw) / 2.0;
    let bh = 58.0;
    let mut y = h * 0.43;
    if button("PLAY OFFLINE VS AI", bx, y, bw, bh, BLUE) {
        return Screen::Setup;
    }
    y += 76.0;
    if button("RANK GUIDE", bx, y, bw, bh, PANEL) {
        return Screen::Guide;
    }
    y += 76.0;
    if button("SETTINGS", bx, y, bw, bh, PANEL) {
        return Screen::Settings;
    }
    draw_text("OFFLINE FIRST  •  NO ACCOUNT REQUIRED", 18.0, h - 28.0, 12.0, CREAM);
    Screen::Home
}

fn setup() -> Screen {
    let w = screen_width();
    let h = screen_height();
    header("NEW BATTLE");
    draw_text("Choose your difficulty", 24.0, 140.0, 22.0, CREAM);
    if button("EASY", 24.0, 170.0, w - 48.0, 54.0, BLUE) {}
    if button("NORMAL", 24.0, 238.0, w - 48.0, 54.0, PANEL) {}
    if button("HARD", 24.0, 306.0, w - 48.0, 54.0, PANEL) {}
    draw_text("You command the BLUE army.", 24.0, 410.0, 18.0, CREAM);
    if button("START BATTLE", 24.0, h - 150.0, w - 48.0, 58.0, BLUE) {
        return Screen::Battlefield;
    }
    if button("BACK", 24.0, h - 78.0, w - 48.0, 48.0, PANEL) {
        return Screen::Home;
    }
    Screen::Setup
}

fn battlefield() -> Screen {
    let w = screen_width();
    let h = screen_height();
    header("BATTLEFIELD");
    let margin = 12.0;
    let board_w = w - margin * 2.0;
    let cell_w = board_w / 9.0;
    let cell_h = ((h - 190.0) / 8.0).min(cell_w * 1.18);
    let board_h = cell_h * 8.0;
    let top = 100.0;
    for row in 0..8 {
        for col in 0..9 {
            let x = margin + col as f32 * cell_w;
            let y = top + row as f32 * cell_h;
            let shade = if (row + col) % 2 == 0 {
                Color::new(0.73, 0.65, 0.48, 1.0)
            } else {
                Color::new(0.53, 0.44, 0.31, 1.0)
            };
            draw_rectangle(x, y, cell_w - 1.0, cell_h - 1.0, shade);
            if row < 2 {
                draw_circle(x + cell_w / 2.0, y + cell_h / 2.0, cell_w * 0.30, RED);
            } else if row > 5 {
                draw_circle(x + cell_w / 2.0, y + cell_h / 2.0, cell_w * 0.30, BLUE);
            }
        }
    }
    let status_y = top + board_h + 18.0;
    panel(14.0, status_y, w - 28.0, 58.0, PANEL);
    draw_text("YOUR TURN  •  SELECT A PIECE", 26.0, status_y + 36.0, 16.0, GOLD);
    if button("MENU", 14.0, h - 62.0, w - 28.0, 46.0, PANEL) {
        return Screen::Home;
    }
    Screen::Battlefield
}

fn info_screen(title: &str, body: &str, back_to: Screen) -> Screen {
    let w = screen_width();
    let h = screen_height();
    header(title);
    let lines: Vec<&str> = body.split('\n').collect();
    for (i, line) in lines.iter().enumerate() {
        draw_text(line, 24.0, 140.0 + i as f32 * 34.0, 18.0, CREAM);
    }
    if button("BACK", 24.0, h - 78.0, w - 48.0, 48.0, PANEL) {
        return Screen::Home;
    }
    back_to
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut screen = Screen::Home;
    loop {
        clear_background(NAVY);
        screen = match screen {
            Screen::Home => home(),
            Screen::Setup => setup(),
            Screen::Battlefield => battlefield(),
            Screen::Guide => info_screen(
                "RANK GUIDE",
                "Five-Star General\\nGeneral • Lieutenant General\\nMajor General • Brigadier General\\nColonel • Lieutenant Colonel\\nMajor • Captain • Lieutenant\\nSergeant • Private • Spy • Flag",
                Screen::Guide,
            ),
            Screen::Settings => info_screen(
                "SETTINGS",
                "Sound: ON\\nDisplay: AUTO\\nGame mode: OFFLINE",
                Screen::Settings,
            ),
        };
        next_frame().await;
    }
}
