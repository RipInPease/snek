use std::io::Write;

use crossterm::style;
use crossterm::cursor;

pub mod utils;

/// Draw something on the terminal
pub trait Draw {
    fn draw<W>(&self, draw_to: &mut W) 
    where W: Write;
}

#[derive(Debug, PartialEq, Clone)]
pub enum Direction {
    Up,
    Down,
    Right,
    Left,
}

impl Direction {
    /// Returns what the opposite of your direction would be
    pub fn opposite_of(&self) -> Self {
        match self {
            Self::Up    => Self::Down,
            Self::Down  => Self::Up,
            Self::Right => Self::Left,
            Self::Left  => Self::Right,
        }
    }
}

pub struct Snek {
    // Positions stored in (X, Y)
    pieces: Vec<(u16, u16)>,
    direction: Option<Direction>,

    // If we are currently eating an apple
    eating_good: bool
}

impl Snek {
    /// Creates a new snek
    pub fn new(start_x: u16, start_y: u16) -> Self {
        Self {
            pieces: vec![(start_x, start_y)],
            direction: None,
            eating_good: false
        }
    }

    /// Gives the position of its head
    #[inline(always)]
    pub fn head(&self) -> (u16, u16) {
        self.pieces[0]
    }

    /// Gives a mutable reference to its head
    #[inline(always)]
    pub fn head_mut(&mut self) -> &mut (u16, u16) {
        &mut self.pieces[0]
    }

    /// Updates the position of the snek returning `true if any overflow to position occured`
    pub fn update_position(&mut self) -> bool {
        if self.direction.is_none() { return false }


        if self.eating_good {
            let new_head = self.head();
            self.pieces.insert(0, new_head);

            self.eating_good = false;
        } else {
            self.shift_pieces();
        }

        match self.direction.as_ref().unwrap() {
            Direction::Up       => utils::overflowing_sub(&mut self.head_mut().1, 1),
            Direction::Down     => utils::overflowing_add(&mut self.head_mut().1, 1),
            Direction::Right    => utils::overflowing_add(&mut self.head_mut().0, 1),
            Direction::Left     => utils::overflowing_sub(&mut self.head_mut().0, 1),
        }
    }

    fn shift_pieces(&mut self) {
        for i in (1..self.pieces.len()).rev() {
            self.pieces[i] = self.pieces[i-1]
        }
    }

    /// Returns `true` if new position was accepted, else returns `false`
    pub fn try_set_direction(&mut self, new_direction: Direction) -> bool {
        match self.direction {
            None => self.direction = Some(new_direction),
            Some(ref old_direction) => {
                if old_direction.opposite_of() == new_direction && self.pieces.len() > 1 {
                    return false
                }

                self.direction = Some(new_direction)
            }
        }

        true
    }

    /// Returns `true` if ouroborus
    pub fn ouroborus(&self) -> bool {
        if self.pieces.len() > 1 {
            self.pieces[1..].contains(&self.head())
        } else {
            false
        }
    }

    /// Stupid functions gives the char for the mouth
    fn mouth_char(&self) -> char {
        if self.direction.is_none() {
            return '█';
        }
        
        match self.direction.as_ref().unwrap() {
            Direction::Up       => '🮦',
            Direction::Down     => '🮧',
            Direction::Right    => '🮤',
            Direction::Left     => '🮥',
        }
    }
}

impl Draw for Snek {
    fn draw<W>(&self, draw_to: &mut W) 
    where W: Write
    {
        // Draw head
        crossterm::queue!(
            draw_to,
            style::SetForegroundColor(style::Color::DarkGreen),
            cursor::MoveTo(self.head().0, self.head().1),
            style::Print(self.mouth_char()),
            style::SetForegroundColor(style::Color::Green),
        ).expect("Failed to draw snek");

        // Draw body
        for (x, y) in self.pieces.iter().skip(1) {
            crossterm::queue!(
                draw_to,
                cursor::MoveTo(*x, *y),
                style::Print("█"),
            ).expect("Failed to draw snek");
        }
    }
}


pub struct Grid {
    width: u16,
    height: u16,
    snek: Snek,
    apple: (u16, u16)
}

impl Grid {
    pub fn update(&mut self) {
        self.snek.update_position();

        if self.snek.head() == self.apple {
            self.snek.eating_good = true;

            self.new_apple();
        }
    }

    /// Creates a new apple
    pub fn new_apple(&mut self) {
        let new_pos = self.new_apple_pos();
        self.apple = new_pos;
    }

    /// Generates a new apple position
    fn new_apple_pos(&self) -> (u16, u16) {
        let mut pos = (
            rand::random_range(1..self.width),
            rand::random_range(1..self.height),
        );

        while self.snek.pieces.contains(&pos) {
            pos = (
                rand::random_range(0..self.width),
                rand::random_range(0..self.height),
            );
        }

        pos
    }

    /// Returns `true if snake should die`
    pub fn should_die(&self) -> bool {
        let head = self.snek.head();

        head.0 == 0 || 
        head.0 >= self.width || 
        head.1 == 0 || 
        head.1 >= self.height || 
        self.snek.ouroborus()
    }

    /// Returns `true` if new position was accepted, else returns `false`
    pub fn try_set_direction(&mut self, new_direction: Direction) -> bool {
        self.snek.try_set_direction(new_direction)
    }
}

impl Default for Grid {
    fn default() -> Self {
        let default_width = 40;
        let default_height = 40;


        let mut res = Self {
            width: default_width,
            height: default_height,
            snek: Snek::new(default_height / 2, default_height / 2),
            apple: (20, 10)
        };

        res.new_apple();

        res
    }
}

impl Draw for Grid {
    fn draw<W>(&self, draw_to: &mut W) 
    where W: Write
    {
        // Draw the border
        crossterm::queue!(
            draw_to,
            style::SetForegroundColor(style::Color::White),
        ).expect("Failed to draw grid");

        for x in 0..=self.width {
            for y in 0..=self.height {
                if (y != 0 && y != self.height) && (x != 0 && x != self.width) { continue }

                crossterm::queue!(
                    draw_to,
                    cursor::MoveTo(x, y),
                    style::Print("█")
                ).expect("Failed to draw grid");
            }
        }

        // Draw the apple
        crossterm::queue!(
            draw_to,
            cursor::MoveTo(self.apple.0, self.apple.1),
            style::SetForegroundColor(style::Color::Red),
            style::Print("█")
        ).expect("Failed to draw apple");

        self.snek.draw(draw_to);
    }
}