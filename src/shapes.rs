use crate::get_set_vars;

use crate::BoardItem;
use crate::BoardVars;

pub fn get_owned_shapes_directories() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let shape_directories = get_set_vars::get_shape_directories_from_file();
    for directory in shape_directories.lines() {
        if directory.trim() == "" {continue}
        let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data = get_set_vars::get_from_file(shape_data_path.as_str());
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

pub fn get_unowned_shapes_directory_name_points() -> Vec<(String, String, u32)> {
    let mut names: Vec<(String, String, u32)> = Vec::new();
    let shape_directories = get_set_vars::get_shape_directories_from_file();
    for directory in shape_directories.lines() {
        if directory.trim() == "" {continue}
        let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
        let shape_data = get_set_vars::get_from_file(shape_data_path.as_str());
        let mut shape_name = "";
        let mut shape_points = 0;
        for line in shape_data.lines() {
            let trimmed_line = line.trim();
            if trimmed_line == "" {continue}
            let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
            let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
            match key {
                "name" => {shape_name = value;}
                "points" => {shape_points = value.parse::<u32>().unwrap()}
                "owned" => {if value == "false" {names.push((String::from(directory), String::from(shape_name), shape_points))}}
                _ => {}
            }
        }
    }
    names
}

fn get_shape_character_pos(file_path: String) -> (Vec<(char, (u32, u32))>, u32, u32){
    let mut character_pos: Vec<(char, (u32, u32))> = Vec::new(); 
    let mut y: u32 = 0;
    let mut x: u32 = 0;
    let shape = get_set_vars::get_from_file(file_path.as_str());
    for line in shape.lines() {
        x = 0;
        for character in line.chars() {
            if character != '#' {
                character_pos.push((character, (y, x)));
            }
            x += 1;
        }
        y += 1;
    }
    (character_pos, y, x)
}

pub fn new_shape(shape_directory: String) -> Shape {
    let shape_data_path = format!("./shape_files/{}/shape_data.txt", shape_directory);
    let shape_data = get_set_vars::get_from_file(shape_data_path.as_str());
    let mut name = String::new();
    let mut point_payout: u32 = 0;
    for line in shape_data.lines() {
        let trimmed_line = line.trim();
        if trimmed_line == "" {continue}
        let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
        let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
        match key {
            "name" => {name = value.to_string();}
            "points" => {
                point_payout = value.parse::<u32>().unwrap();
                break;
            }
            _ => {}
        }
    }
    let path_to_shape_file = format!("./shape_files/{}/{}", shape_directory, name);
    let shape_positions = get_shape_character_pos(path_to_shape_file);
    Shape::new(name, shape_positions.0, point_payout, shape_positions.1, shape_positions.2)
}

pub struct Shape {
    pub item_number: usize,
    pub item_vars: Vec<(char, (u32, u32))>,
    pub point_payout: u32,
    pub name: String,
    pub length: u32,
    pub width: u32,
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

    pub fn new(name: String, item_vars: Vec<(char, (u32, u32))>, point_payout: u32, length: u32, width: u32) -> Shape {
        Shape {
            name,
            item_vars,
            point_payout,
            item_number: 0,
            length,
            width,
        }
    }
}