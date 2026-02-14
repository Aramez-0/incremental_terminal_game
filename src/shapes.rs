use std::fs::read_to_string;

use crate::BoardItem;
use crate::BoardVars;

pub fn get_owned_shapes_directories() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let shape_directories = read_to_string("./shape_files/shape_directories.txt").expect("./shape_files/shapes_directories.txt");
    for directory in shape_directories.lines() {
        if directory.trim() == "" {continue}
        let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data_expect_msg = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data = read_to_string(shape_data_path).expect(&shape_data_expect_msg);
        for line in shape_data.lines() {
            let trimmed_line = line.trim();
            if trimmed_line == "" {continue}
            let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
            let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
            match key {
                "owned" => {if value == "true" {names.push(String::from(directory))}}
                _ => {}
            }
        }
    }
    names
}

pub fn get_unowned_shapes_directory_name_points() -> Vec<(String, String, i32)> {
    let mut names: Vec<(String, String, i32)> = Vec::new();
    let shape_directories = read_to_string("./shape_files/shape_directories.txt").expect("./shape_files/shapes_directories.txt");
    for directory in shape_directories.lines() {
        if directory.trim() == "" {continue}
        let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data_expect_msg = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data = read_to_string(shape_data_path).expect(&shape_data_expect_msg);
        let mut shape_name = "";
        let mut shape_points = 0;
        for line in shape_data.lines() {
            let trimmed_line = line.trim();
            if trimmed_line == "" {continue}
            let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
            let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
            match key {
                "name" => {shape_name = value;}
                "points" => {shape_points = value.parse::<i32>().unwrap()}
                "owned" => {if value == "false" {names.push((String::from(directory), String::from(shape_name), shape_points))}}
                _ => {}
            }
        }
    }
    names
}

fn get_shape_character_pos(file_path: String) -> Vec<(char, (i32, i32))>{
    let mut character_pos: Vec<(char, (i32, i32))> = Vec::new(); 
    let mut y = 0;
    for line in read_to_string(file_path).expect("get_shape_character_pos").lines() {
        let mut x = 0;
        for character in line.chars() {
            if character != '#' {
                character_pos.push((character, (y, x)));
            }
            x += 1;
        }
        y += 1;
    }
    character_pos
}

pub fn new_shape(shape_directory: String) -> Shape {
    let file_path = format!("./shape_files/{}/shape_data.txt", shape_directory);
    let shape_data_expect = format!("./shape_files/{}/shape_data.txt", shape_directory);
    let shape_data = read_to_string(file_path).expect(&shape_data_expect);
    let mut name = String::new();
    let mut point_payout: i32 = 0;
    for line in shape_data.lines() {
        let trimmed_line = line.trim();
        if trimmed_line == "" {continue}
        let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
        let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
        match key {
            "name" => {name = value.to_string();}
            "points" => {
                point_payout = value.parse::<i32>().unwrap();
                break;
            }
            _ => {}
        }
    }
    let path_to_shape_file = format!("./shape_files/{}/{}", shape_directory, name);
    let item_vars = get_shape_character_pos(path_to_shape_file);
    Shape::new(name, item_vars, point_payout)
}

pub struct Shape {
    pub item_number: usize,
    pub item_vars: Vec<(char, (i32, i32))>,
    pub point_payout: i32,
    pub name: String,
}

impl Shape {
    pub fn next(&mut self, board: &mut BoardVars) -> bool{
        if self.item_number < self.item_vars.len() {
            board.add_item(
                BoardItem::new(
                    self.item_vars[self.item_number].0,
                    self.item_vars[self.item_number].1
                )
            );
            self.item_number += 1;
            true
        } else {
            false
        }
    }

    pub fn new(name: String, item_vars: Vec<(char, (i32, i32))>, point_payout: i32) -> Shape {
        Shape {
            name,
            item_vars,
            point_payout,
            item_number: 0,
        }
    }
}