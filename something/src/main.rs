use std::cmp::PartialEq;
use std::env::join_paths;
use std::{io, thread};
use std::io::Write;
use std::sync::{Arc, Mutex};
use rand::Rng;

#[derive(Copy, Clone, PartialEq)]
enum Cell {
    Empty,
    Filled,
    Hint
}


#[derive(Copy, Clone, PartialEq)]
enum Move {
    Left, Right, Down, Crash, RotateClockwise, RotateCounterClockwise
}


#[derive(Copy, Clone, PartialEq)]
struct V2 {
    x : u32,
    y : u32
}


const BOARD_HEIGHT : usize = 20;
const BOARD_WIDTH : usize = 10;

struct Board {

    cells: [[Cell; BOARD_WIDTH]; BOARD_HEIGHT],

    falling_cells: Vec<V2>,

    pivot: V2,

    is_falling: bool

}

fn clear_terminal() {
    print!("{esc}c", esc = 27 as char);

}

use crossterm::event::{self, KeyCode, KeyEvent, Event, KeyEventKind};
use std::time::Duration;

fn get_move() -> Option<Move> {

    let mut last_move = None;

    while event::poll(Duration::from_secs(0)).unwrap() {

        if let Event::Key(key_event) = event::read().unwrap() {

            if key_event.kind == KeyEventKind::Press {
                last_move = match key_event.code {
                    KeyCode::Char('x') => Some(Move::Crash),
                    KeyCode::Char('s') => Some(Move::Down),
                    KeyCode::Char('d') => Some(Move::Right),
                    KeyCode::Char('a') => Some(Move::Left),
                    KeyCode::Char('q') => Some(Move::RotateCounterClockwise),
                    KeyCode::Char('w') => Some(Move::RotateClockwise),

                    KeyCode::Left => Some(Move::Left),
                    KeyCode::Right => Some(Move::Right),
                    KeyCode::Down => Some(Move::Down),
                    _ => last_move,
                };

            }
        }
    }

    last_move
}




impl Board {

    fn new() -> Board {
        Board {
            cells: [[Cell::Empty; BOARD_WIDTH]; BOARD_HEIGHT],

            falling_cells: Vec::new(),

            pivot: V2 { x: 0, y: 0 },

            is_falling: false
        }
    }

    fn print_board(&self) {

        clear_terminal();

        let mut cells_copy = self.cells.clone();

        let vx = self.pivot.x as i32;
        let mut vy  = self.pivot.y as i32;

        while self.is_empty(vx, vy) {

            cells_copy[vy as usize][vx as usize] = Cell::Hint;
            vy += 1;

        }

        for v in &self.falling_cells {

            cells_copy[v.y as usize][v.x as usize] = Cell::Filled;

        }

        for row in cells_copy {

            for cell in row {
                print!("{}", match cell {
                    Cell::Empty => ". ",
                    Cell::Filled => "[]",
                    Cell::Hint => "* "
                });
            }
            println!();

        }
        println!();
    }

    fn is_empty(&self, x: i32, y: i32) -> bool {

        if 0 <= y && y < self.cells.len() as i32 && 0 <= x && x < self.cells[0].len() as i32 {

            if self.cells[y as usize][x as usize] == Cell::Empty {
                return true;
            }
        }

        false
    }

    fn move_falling_if_empty(&mut self, x_move: i32, y_move: i32) -> bool {

        for i in 0..self.falling_cells.len() {

            let x = self.falling_cells[i].x;
            let y = self.falling_cells[i].y;

            if !self.is_empty(x as i32 + x_move, y as i32 + y_move) {
                return false;
            }

        }

        for i in 0..self.falling_cells.len() {

            self.falling_cells[i].x = (self.falling_cells[i].x as i32 + x_move) as u32;
            self.falling_cells[i].y = (self.falling_cells[i].y as i32 + y_move) as u32;

        }

        self.pivot.x = (self.pivot.x as i32 + x_move) as u32;
        self.pivot.y = (self.pivot.y as i32 + y_move) as u32;

        true

    }

    fn fall(&mut self) {

        let moved = self.move_falling_if_empty(0, 1);

        if !moved {
            for i in 0..self.falling_cells.len() {

                let x = self.falling_cells[i].x as usize;
                let y = self.falling_cells[i].y as usize;

                self.cells[y][x] = Cell::Filled;

            }

            self.falling_cells.clear();

            self.is_falling = false;
        }
    }

    fn rotate(&mut self, clockwise: bool) {

        let px = self.pivot.x as i32;
        let py = self.pivot.y as i32;

        let mut rotated_cells = Vec::new();

        for cell in &self.falling_cells {
            let x = cell.x as i32;
            let y = cell.y as i32;

            let (new_x, new_y) = if clockwise {
                (px - (y - py), py + (x - px))

            } else {
                (px + (y - py), py - (x - px))

            };

            if new_x < 0 || new_x >= 10 || new_y < 0 || new_y >= 20 {
                return;
            }
            if self.cells[new_y as usize][new_x as usize] == Cell::Filled {
                return;
            }

            rotated_cells.push(V2 {
                x: new_x as u32,
                y: new_y as u32,
            });
        }

        self.falling_cells = rotated_cells;
    }

    fn cleanup(&mut self) {
        let mut rows_to_clear: Vec<usize> = Vec::new();

        for (i, row) in self.cells.iter().enumerate() {
            if row.iter().all(|&cell| cell == Cell::Filled) {
                rows_to_clear.push(i);
            }
        }

        for &row_index in rows_to_clear.iter().rev() {

            for y in (1..=row_index).rev() {
                self.cells[y] = self.cells[y - 1];
            }

            self.cells[0] = [Cell::Empty; BOARD_WIDTH];

            self.print_board();

            wait(50);

        }

    }

    fn new_shape(&mut self) {

        let mut rng = rand::thread_rng();
        let n = rng.gen_range(0..7);

        let start_x = 4;
        let start_y = 0;

        self.falling_cells.clear();

        let shape_str: &[&str] = match n {
            0 => &["##", "##"],             // O
            1 => &["#", "#", "#", "#"],     // I
            2 => &[" ##", "## "],            // S
            3 => &["## ", " ##"],            // Z
            4 => &["# ", "# ", "##"],       // L
            5 => &[" #", " #", "##"],       // J
            _ => &["###", " # "],            // T
        };

        for (row_idx, row_text) in shape_str.iter().enumerate() {
            for (col_idx, ch) in row_text.chars().enumerate() {
                if ch == '#' {
                    self.falling_cells.push(V2 {
                        x: (start_x as usize + col_idx) as u32,
                        y: (start_y as usize + row_idx) as u32,
                    });
                }
            }
        }

        self.pivot = V2 { x: start_x + (shape_str[0].len() as f32 / 2.0f32) as u32, y: start_y + (shape_str.len() as f32 / 2.0f32) as u32 };

    }

}


fn wait(time : i32) {
    thread::sleep(Duration::from_millis(time as u64));
}

fn main() {

    let mut board = Board::new();

    board.new_shape();

    board.print_board();

    let ticks = Arc::new(Mutex::new(0));

    let timer_ticks = Arc::clone(&ticks);

    thread::spawn(move || {
        loop {
            wait(200);

            // Lock the mutex to increment the value
            let mut num = timer_ticks.lock().unwrap();
            *num += 1;
            // The lock is automatically released when 'num' goes out of scope
        }
    });

    loop {

        // thread::sleep(Duration::from_millis(100));
        // wait(200);

        let mut dirty = false;

        if board.is_falling {

            let mov = get_move();

            if mov.is_some() {
                match mov.unwrap() {
                    Move::Left => {board.move_falling_if_empty(-1, 0); }
                    Move::Right => {board.move_falling_if_empty(1, 0); }
                    Move::Down => board.fall(),
                    Move::Crash => {

                        while board.is_falling {
                            board.fall();
                        }
                    }

                    Move::RotateClockwise => board.rotate(true),
                    Move::RotateCounterClockwise => board.rotate(false),

                    // _ => {  }
                }

                dirty = true;
            }
            else {

                let mut num_ticks = ticks.lock().unwrap();

                while *num_ticks > 0 {
                    board.fall();
                    dirty = true;

                    *num_ticks -= 1;
                }


            }

            if dirty {
                board.print_board();
            }

        }

        else {


            board.cleanup();

            board.new_shape();

            board.print_board();

            wait(400);

            board.is_falling = true;

            let mut num = ticks.lock().unwrap();
            *num = 0;

        }

    }

}