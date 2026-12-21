// src/core/tests/odytty_el_probe.rs
// SPDX-License-Identifier: GPL-3.0-only
//! Probe: erase-in-line after a row exactly as wide as the window.

use super::*;

fn row_cells(terminal: &Terminal, row: usize, columns: usize) -> String {
    (0..columns)
        .map(|column| terminal.screen().cell(row, column).unwrap().ch)
        .collect()
}

#[test]
fn async_prompt_sequence_blanks_last_cell() {
    // Save cursor, move up one row, carriage return, a 24-column row, erase
    // to end of row, restore cursor.
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r123456789012345678901234\x1b[K\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123 ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn erase_line_clears_pending_wrap() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}

#[test]
fn erase_line_before_write_keeps_full_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r\x1b[K123456789012345678901234\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "123456789012345678901234");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn short_row_then_erase_line_then_print_stays_on_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}
