use macroquad::prelude::*;
use std::collections::VecDeque;

const COLS: i32 = 24;
const ROWS: i32 = 18;
const CELL: f32 = 32.0;
const TICK: f32 = 0.12;

fn tick_interval(score: u32) -> f32 {
    (TICK / (1.0 + score as f32 * 0.03)).max(0.06)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Walls,
    Wrap,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Select,
    Play,
}

impl Dir {
    fn delta(self) -> Pos {
        match self {
            Dir::Up => Pos { x: 0, y: -1 },
            Dir::Down => Pos { x: 0, y: 1 },
            Dir::Left => Pos { x: -1, y: 0 },
            Dir::Right => Pos { x: 1, y: 0 },
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

struct Game {
    snake: VecDeque<Pos>,
    dir: Dir,
    pending_dir: Dir,
    food: Pos,
    score: u32,
    acc: f32,
    dead: bool,
    mode: Mode,
    screen: Screen,
}

impl Game {
    fn new() -> Self {
        let mut snake = VecDeque::new();
        snake.push_back(Pos { x: 12, y: 9 });
        snake.push_back(Pos { x: 11, y: 9 });
        snake.push_back(Pos { x: 10, y: 9 });
        let food = Self::spawn_food(&snake);
        Game {
            snake,
            dir: Dir::Right,
            pending_dir: Dir::Right,
            food,
            score: 0,
            acc: 0.0,
            dead: false,
            mode: Mode::Walls,
            screen: Screen::Select,
        }
    }

    fn spawn_food(snake: &VecDeque<Pos>) -> Pos {
        for _ in 0..512 {
            let p = Pos {
                x: rand::gen_range(0, COLS),
                y: rand::gen_range(0, ROWS),
            };
            if !snake.contains(&p) {
                return p;
            }
        }
        // Board nearly full: fall back to a deterministic scan.
        for y in 0..ROWS {
            for x in 0..COLS {
                let p = Pos { x, y };
                if !snake.contains(&p) {
                    return p;
                }
            }
        }
        Pos { x: 0, y: 0 } // unreachable unless the board is completely full
    }

    fn reset(&mut self) {
        let mode = self.mode;
        *self = Game::new();
        self.mode = mode;
        self.screen = Screen::Play;
    }

    fn return_to_select(&mut self) {
        self.screen = Screen::Select;
    }

    fn tick(&mut self) {
        // Apply the most recent direction input (prevents 180° turns within one tick).
        if self.pending_dir != self.dir.opposite() {
            self.dir = self.pending_dir;
        }
        let d = self.dir.delta();
        let head = self.snake.front().unwrap();
        let mut next = Pos {
            x: head.x + d.x,
            y: head.y + d.y,
        };

        // Wall handling: lethal in Walls mode, wrap around in Wrap mode
        if self.mode == Mode::Walls {
            if next.x < 0 || next.x >= COLS || next.y < 0 || next.y >= ROWS {
                self.dead = true;
                return;
            }
        } else {
            next.x = next.x.rem_euclid(COLS);
            next.y = next.y.rem_euclid(ROWS);
        }

        let eats = next == self.food;
        // Body collision (tail cell moves away unless we eat, so exclude it then)
        let body: Vec<Pos> = if eats {
            self.snake.iter().cloned().collect()
        } else {
            self.snake
                .iter()
                .take(self.snake.len() - 1)
                .cloned()
                .collect()
        };
        if body.contains(&next) {
            self.dead = true;
            return;
        }

        self.snake.push_front(next);
        if eats {
            self.score += 1;
            self.food = Self::spawn_food(&self.snake);
        } else {
            self.snake.pop_back();
        }
    }

    fn handle_select_input(&mut self) {
        if is_key_pressed(KeyCode::Key1) {
            self.mode = Mode::Walls;
            self.reset();
        } else if is_key_pressed(KeyCode::Key2) {
            self.mode = Mode::Wrap;
            self.reset();
        }
    }

    fn handle_input(&mut self) {
        let dirs = [
            (KeyCode::Up, Dir::Up),
            (KeyCode::Down, Dir::Down),
            (KeyCode::Left, Dir::Left),
            (KeyCode::Right, Dir::Right),
            (KeyCode::W, Dir::Up),
            (KeyCode::S, Dir::Down),
            (KeyCode::A, Dir::Left),
            (KeyCode::D, Dir::Right),
        ];
        for (key, dir) in dirs {
            if is_key_pressed(key) {
                // Ignore reversal of the currently committed direction
                if dir != self.dir.opposite() {
                    self.pending_dir = dir;
                }
            }
        }
    }

    fn draw_select(&self) {
        clear_background(Color::new(0.03, 0.04, 0.06, 1.0));
        let cx = COLS as f32 * CELL / 2.0;
        let cy = ROWS as f32 * CELL / 2.0;

        draw_text(
            "S N A K E",
            cx - measure_text("S N A K E", None, 56, 1.0).width / 2.0,
            cy - 160.0,
            56.0,
            WHITE,
        );
        draw_text(
            "Choose a game mode",
            cx - measure_text("Choose a game mode", None, 24, 1.0).width / 2.0,
            cy - 110.0,
            24.0,
            GRAY,
        );

        // Mode 1: Walls
        let w = 260.0;
        let h = 120.0;
        let x1 = cx - w - 30.0;
        let x2 = cx + 30.0;
        let y = cy - 65.0;
        draw_rectangle(x1, y, w, h, Color::new(0.10, 0.04, 0.04, 1.0));
        draw_rectangle_lines(x1, y, w, h, 2.0, Color::new(0.8, 0.2, 0.2, 0.9));
        draw_text("1", x1 + 20.0, y + 45.0, 36.0, RED);
        draw_text("WALLS", x1 + 70.0, y + 40.0, 30.0, WHITE);
        draw_text("Touching the edges", x1 + 20.0, y + 75.0, 15.0, GRAY);
        draw_text("ends the game", x1 + 20.0, y + 97.0, 15.0, GRAY);

        // Mode 2: Wrap
        draw_rectangle(x2, y, w, h, Color::new(0.03, 0.08, 0.12, 1.0));
        draw_rectangle_lines(x2, y, w, h, 2.0, Color::new(0.3, 0.6, 0.9, 0.9));
        draw_text("2", x2 + 20.0, y + 45.0, 36.0, SKYBLUE);
        draw_text("WRAP", x2 + 70.0, y + 40.0, 30.0, WHITE);
        draw_text("Exiting one side", x2 + 20.0, y + 75.0, 15.0, GRAY);
        draw_text("enters the other", x2 + 20.0, y + 97.0, 15.0, GRAY);

        let hint = "Press 1 or 2 to start";
        draw_text(
            hint,
            cx - measure_text(hint, None, 20, 1.0).width / 2.0,
            cy + 110.0,
            20.0,
            GRAY,
        );
    }

    fn draw(&self) {
        if self.screen == Screen::Select {
            self.draw_select();
            return;
        }
        clear_background(BLACK);

        // Board
        draw_rectangle(
            0.0,
            0.0,
            COLS as f32 * CELL,
            ROWS as f32 * CELL,
            Color::new(0.04, 0.06, 0.08, 1.0),
        );

        // Subtle grid
        for x in 0..=COLS {
            draw_line(
                x as f32 * CELL,
                0.0,
                x as f32 * CELL,
                ROWS as f32 * CELL,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.04),
            );
        }
        for y in 0..=ROWS {
            draw_line(
                0.0,
                y as f32 * CELL,
                COLS as f32 * CELL,
                y as f32 * CELL,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.04),
            );
        }

        // Border: solid warning color in Walls mode, dashed-look faint in Wrap mode
        let border_color = match self.mode {
            Mode::Walls => Color::new(0.8, 0.2, 0.2, 0.8),
            Mode::Wrap => Color::new(0.3, 0.6, 0.9, 0.35),
        };
        draw_rectangle_lines(
            0.0,
            0.0,
            COLS as f32 * CELL,
            ROWS as f32 * CELL,
            3.0,
            border_color,
        );

        // Food (pulsing apple)
        let t = get_time() as f32;
        let pulse = 1.0 + 0.12 * (t * 5.0).sin();
        let fcx = self.food.x as f32 * CELL + CELL / 2.0;
        let fcy = self.food.y as f32 * CELL + CELL / 2.0;
        draw_circle(fcx, fcy, CELL * 0.38 * pulse, RED);
        draw_circle(
            fcx,
            fcy,
            CELL * 0.22 * pulse,
            Color::new(1.0, 0.6, 0.6, 1.0),
        );

        // Snake: head bright green, body gradient to dark
        let n = self.snake.len();
        for (i, p) in self.snake.iter().enumerate() {
            let f = i as f32 / n.max(1) as f32;
            let x = p.x as f32 * CELL;
            let y = p.y as f32 * CELL;
            let color = if i == 0 {
                Color::new(0.55, 0.95, 0.3, 1.0)
            } else {
                Color::new(0.1 + 0.25 * (1.0 - f), 0.7, 0.2 + 0.2 * (1.0 - f), 1.0)
            };
            draw_rectangle(x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0, color);
        }
        // Eyes on head
        if let Some(head) = self.snake.front() {
            let hx = head.x as f32 * CELL;
            let hy = head.y as f32 * CELL;
            let (ox, oy) = match self.dir {
                Dir::Up => (0.0, -6.0),
                Dir::Down => (0.0, 6.0),
                Dir::Left => (-6.0, 0.0),
                Dir::Right => (6.0, 0.0),
            };
            draw_circle(hx + CELL / 2.0 + ox, hy + CELL / 2.0 + oy, 3.0, WHITE);
        }

        // HUD
        draw_text(format!("Score: {}", self.score), 16.0, 24.0, 24.0, WHITE);
        let speed = tick_interval(self.score);
        draw_text(
            format!("Speed x{:.1}", TICK / speed),
            16.0,
            52.0,
            18.0,
            GRAY,
        );

        // Mode indicator (top-right)
        let mode_text = match self.mode {
            Mode::Walls => "Mode: Walls",
            Mode::Wrap => "Mode: Wrap",
        };
        let mode_color = match self.mode {
            Mode::Walls => RED,
            Mode::Wrap => SKYBLUE,
        };
        let tw = measure_text(mode_text, None, 20, 1.0).width;
        draw_text(
            mode_text,
            COLS as f32 * CELL - tw - 16.0,
            28.0,
            20.0,
            mode_color,
        );

        if self.dead {
            draw_rectangle(
                0.0,
                0.0,
                COLS as f32 * CELL,
                ROWS as f32 * CELL,
                Color::new(0.0, 0.0, 0.0, 0.55),
            );
            let cx = COLS as f32 * CELL / 2.0;
            let cy = ROWS as f32 * CELL / 2.0;
            let center = |s: &str, size: u16, y: f32, color: Color| {
                draw_text(
                    s,
                    cx - measure_text(s, None, size, 1.0).width / 2.0,
                    y,
                    size as f32,
                    color,
                );
            };
            center("GAME OVER", 48, cy - 30.0, RED);
            center(&format!("Score: {}", self.score), 28, cy + 10.0, WHITE);
            center("Press R or Space for mode select", 20, cy + 55.0, GRAY);
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: COLS * CELL as i32,
        window_height: ROWS * CELL as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        // Mode selection screen
        if game.screen == Screen::Select {
            game.handle_select_input();
            game.draw();
            next_frame().await;
            continue;
        }

        // Restart / quit-to-select keys (works both alive and dead)
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::R) {
            game.return_to_select();
            continue;
        }

        if !game.dead {
            game.handle_input();
        }

        let dt = get_frame_time();
        game.acc += dt;
        let speed = tick_interval(game.score);
        while game.acc >= speed {
            game.acc -= speed;
            if !game.dead {
                game.tick();
            }
        }

        game.draw();
        next_frame().await;
    }
}
