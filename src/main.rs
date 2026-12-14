use crossterm::terminal;
use crossterm::cursor;
use crossterm::event;
use crossterm::style;

use snek::Direction;
use snek::Draw;

use std::io::Write;
use std::time;
use std::io::stdout;

fn main() {
    init();
    
    let mut grid = snek::Grid::default();

    let mut last_draw = time::Instant::now() - time::Duration::from_secs(1);

    loop {
        if last_draw.elapsed() >= time::Duration::from_millis(100) {
            grid.update();
            draw(&grid);
            last_draw = time::Instant::now();

            if grid.should_die() {
                end_app();
            }
        }

        handle_input(&mut grid);
    }
}


/// Initializes the terminal
fn init() {
    terminal::enable_raw_mode().expect("Failed to enable raw mode");

    crossterm::execute!(
        std::io::stdout(),
        terminal::Clear(terminal::ClearType::All),
        terminal::Clear(terminal::ClearType::Purge),
        cursor::Hide,
        cursor::DisableBlinking,
    ).expect("Failed to init terminal");
}

/// Kills the application
fn end_app() {
    let mut stdout = stdout();
    terminal::disable_raw_mode().expect("Failed to disable raw mode");

    crossterm::execute!(
        &mut stdout,
        cursor::Show,
        cursor::EnableBlinking,
        cursor::MoveTo(0, 0),
        style::SetForegroundColor(style::Color::White),
        terminal::Clear(terminal::ClearType::All),
        terminal::Clear(terminal::ClearType::Purge),
    ).expect("Failed to init terminal");

    stdout.flush().expect("Failed to draw to terminal");

    std::process::exit(0);
}


/// Draw the screen
fn draw(grid: &snek::Grid) {
    let mut stdout = stdout();

    crossterm::queue!(
        &mut stdout, 
        terminal::BeginSynchronizedUpdate,
        terminal::Clear(terminal::ClearType::All),
        terminal::Clear(terminal::ClearType::Purge),
    ).expect("Failed to draw to terminal");
    
    grid.draw(&mut stdout);
    
    crossterm::queue!(&mut stdout, terminal::EndSynchronizedUpdate).expect("Aids");
    stdout.flush().expect("Failed to draw to terminal");
}

/// Handles input
fn handle_input(grid: &mut snek::Grid) {
    let event = match event::poll(time::Duration::ZERO).expect("Failed to get event") {
        false => return,
        true => event::read().expect("Failed to get event")
    };

    if let event::Event::Key(key_event) = event {
        if !key_event.is_press() { return }

        if key_event.code.is_up() {
            grid.try_set_direction(Direction::Up);
        } else if key_event.code.is_down() {
            grid.try_set_direction(Direction::Down);
        } else if key_event.code.is_right() {
            grid.try_set_direction(Direction::Right);
        } else if key_event.code.is_left() {
            grid.try_set_direction(Direction::Left);
        } else if key_event.modifiers.contains(event::KeyModifiers::CONTROL) && let event::KeyCode::Char(c) = key_event.code && (c == 'c' || c == 'C') {
            // CTRL+C
            println!("Ctrl+c was pressed");
            end_app();
        }
    }
}