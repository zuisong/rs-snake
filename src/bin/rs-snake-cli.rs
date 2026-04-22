use console::{Key, Term, style};
use rs_snake::{Direction, HEIGHT, Point, SnakeGame, WIDTH};
use std::{
    io::{self, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const TICK_RATE: Duration = Duration::from_millis(160);

enum InputEvent {
    Turn(Direction),
    Restart,
    Quit,
}

struct TerminalSession;

impl TerminalSession {
    fn start() -> Self {
        print!("\x1b[?1049h\x1b[?25l");
        let _ = io::stdout().flush();
        Self
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        print!("\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}

fn main() {
    let _session = TerminalSession::start();
    let term = Term::stdout();
    let mut game = SnakeGame::default();
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let reader = Term::stdout();
        loop {
            let Ok(key) = reader.read_key() else {
                break;
            };
            let event = match key {
                Key::ArrowUp | Key::Char('w') => InputEvent::Turn(Direction::Up),
                Key::ArrowDown | Key::Char('s') => InputEvent::Turn(Direction::Down),
                Key::ArrowLeft | Key::Char('a') => InputEvent::Turn(Direction::Left),
                Key::ArrowRight | Key::Char('d') => InputEvent::Turn(Direction::Right),
                Key::Char('r') => InputEvent::Restart,
                Key::Escape | Key::Char('q') => InputEvent::Quit,
                _ => continue,
            };
            if tx.send(event).is_err() {
                break;
            }
        }
    });

    loop {
        let frame_start = Instant::now();

        while let Ok(event) = rx.try_recv() {
            match event {
                InputEvent::Turn(direction) => game.set_direction(direction),
                InputEvent::Restart => game.restart(),
                InputEvent::Quit => return,
            }
        }

        if !game.is_game_over() {
            let _ = game.step();
        }

        let _ = term.move_cursor_to(0, 0);
        print!("{}", render_frame(&game));
        let _ = io::stdout().flush();

        let elapsed = frame_start.elapsed();
        if elapsed < TICK_RATE {
            thread::sleep(TICK_RATE - elapsed);
        }
    }
}

fn render_frame(game: &SnakeGame) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Score: {}  Size: {}x{}  Controls: arrows/WASD, r restart, q quit",
        game.score(),
        WIDTH,
        HEIGHT
    ));
    out.push_str("\n\n");
    let horizontal = "──".repeat(game.width() as usize);
    out.push_str(&format!("┌{}┐\n", horizontal));

    for y in 0..game.height() {
        out.push('│');
        for x in 0..game.width() {
            let point = Point { x, y };
            let cell = if point == game.head() {
                format!("{}", style("██").black().on_green().bold())
            } else if point == game.food() {
                format!("{}", style("▓▓").yellow().on_red().bold())
            } else if game.occupies(point) {
                format!("{}", style("██").green())
            } else {
                "  ".to_string()
            };
            out.push_str(&cell);
        }
        out.push_str("│\n");
    }

    out.push_str(&format!("└{}┘", horizontal));

    if game.is_game_over() {
        out.push_str("\n\nGame over. Press r to restart, q to quit.");
    }

    out
}
