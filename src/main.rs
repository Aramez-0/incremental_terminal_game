use std::time::Duration;
use std::thread::{sleep};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rand::Rng;
use clearscreen::clear;
use std::io::{self, Write};
use std::fs::{File, create_dir, read_to_string, write};
pub mod game_time;
pub mod shapes;

pub struct BoardVars {
    length: i32,
    width: i32,
    items: Vec<BoardItem>,
}

impl BoardVars {
    fn add_item(&mut self, item: BoardItem) {
        self.items.push(item);
    }
}

pub struct BoardItem {
    current_pos: (i32, i32),
    target_pos: (i32, i32),
    character: char,
    completed: bool,
}

impl BoardItem {
    fn is_at_target_pos(&self) -> bool {
        if self.current_pos.0 == self.target_pos.0 && self.current_pos.1 == self.target_pos.1 {
            true
        } else {
            false
        }
    }

    fn is_same_pos(&self, pos: (i32, i32)) -> bool {
        if self.current_pos.0 == pos.0 && self.current_pos.1 == pos.1 {
            true
        } else {
            false
        }
    }

    fn move_current_pos_down(&mut self, board_length: i32) {
        if self.current_pos.0 < board_length - 1 && self.current_pos.0 < self.target_pos.0 {
            self.current_pos.0 += 1;
        }
    }

    fn completed(&mut self) -> bool {
        if self.is_at_target_pos() && !self.completed {
            self.completed = true;
            true
        } else {
            false
        }
    }

    fn new(character: char, target_pos: (i32, i32)) -> BoardItem{
        BoardItem {
            character,
            target_pos,
            current_pos: (0, target_pos.1),
            completed: false,
        }
    }
}

enum SaveValue <'a> {
    Valuei32((&'a str, i32)),
    Valueu64((&'a str, u64)),
    Valuebool((&'a str, bool)),
    ValueString((&'a str, String)),
}

struct GameVars {
    total_gained_points: i32,
    points: i32,
    wait_board_print: u64,
    wait_board_print_reduction: i32,
    owned_shapes: Vec<String>,
    clear_screen: bool,
    text_foreground_color: String,
    text_background_color: String,
}

impl GameVars {
    fn get_save_vars<'a>(&self) -> Vec<SaveValue<'a>> {
        let mut save_values = Vec::new();
        save_values.push(SaveValue::Valuei32(("total_gained_points.txt", self.total_gained_points)));
        save_values.push(SaveValue::Valuei32(("points.txt", self.points)));
        save_values.push(SaveValue::Valueu64(("wait_board_print.txt", self.wait_board_print)));
        save_values.push(SaveValue::Valuei32(("wait_board_print_reduction.txt", self.wait_board_print_reduction)));
        save_values.push(SaveValue::Valuebool(("clear_screen.txt", self.clear_screen)));
        save_values.push(SaveValue::ValueString(("text_foreground_color.txt", self.text_foreground_color.clone())));
        save_values.push(SaveValue::ValueString(("text_background_color.txt", self.text_background_color.clone())));
        save_values
    }

    fn change_text_foreground_color(&mut self, new_color: &str) -> bool {
        match new_color {
            "black" => {self.text_foreground_color = String::from("30"); true},
            "red" => {self.text_foreground_color = String::from("31"); true},
            "green" => {self.text_foreground_color = String::from("32"); true},
            "yellow" => {self.text_foreground_color = String::from("33"); true},
            "blue" => {self.text_foreground_color = String::from("34"); true},
            "magenta" => {self.text_foreground_color = String::from("35"); true},
            "cyan" => {self.text_foreground_color = String::from("36"); true},
            "white" => {self.text_foreground_color = String::from("37"); true},
            "default" => {self.text_foreground_color = String::from("39"); true},
            _ => {false},
        }
    }

    fn change_text_background_color(&mut self, new_color: &str) -> bool {
        match new_color {
            "black" => {self.text_background_color = String::from("40"); true},
            "red" => {self.text_background_color = String::from("41"); true},
            "green" => {self.text_background_color = String::from("42"); true},
            "yellow" => {self.text_background_color = String::from("43"); true},
            "blue" => {self.text_background_color = String::from("44"); true},
            "magenta" => {self.text_background_color = String::from("45"); true},
            "cyan" => {self.text_background_color = String::from("46"); true},
            "white" => {self.text_background_color = String::from("47"); true},
            "default" => {self.text_background_color = String::from("49"); true},
            _ => {false},
        }
    }
}

fn get_i32_from_file(file_path: &str) -> i32 {
    let file_contents = read_to_string(file_path).expect(file_path);
    let parsed_file_conents = file_contents.parse::<i32>().unwrap();
    parsed_file_conents
}

fn get_u64_from_file(file_path: &str) -> u64 {
    let file_contents = read_to_string(file_path).expect(file_path);
    let parsed_file_conents = file_contents.parse::<u64>().unwrap();
    parsed_file_conents
}

fn get_bool_from_file(file_path: &str) -> bool {
    let file_contents = read_to_string(file_path).expect(file_path);
    let parsed_file_conents = if file_contents == "true" {
        true
    } else {
        false
    };
    parsed_file_conents
}

fn get_points_from_file() -> i32 {
    get_i32_from_file("./save_data/points.txt")
}

fn get_total_gained_points_from_file() -> i32 {
    get_i32_from_file("./save_data/total_gained_points.txt")
}

fn get_wait_board_print_reduction_from_file() -> i32 {
    get_i32_from_file("./save_data/wait_board_print_reduction.txt")
}

fn get_clear_screen_from_file() -> bool {
    get_bool_from_file("./save_data/clear_screen.txt")
}

fn get_text_foreground_color_from_file() -> String {
    read_to_string("./save_data/text_foreground_color.txt")
        .expect("could not read from ./save_data/text_foreground_color.txt")
}

fn get_text_background_color_from_file() -> String {
    read_to_string("./save_data/text_background_color.txt")
        .expect("could not read from ./save_data/text_background_color.txt")
}

fn main() {
    let owned_shapes = shapes::get_owned_shapes_directories();
    let points = get_i32_from_file("./save_data/points.txt");
    let total_gained_points = get_i32_from_file("./save_data/total_gained_points.txt");
    let wait_board_print = get_u64_from_file("./save_data/wait_board_print.txt");
    let wait_board_print_reduction = get_i32_from_file("./save_data/wait_board_print_reduction.txt");
    let clear_screen = get_bool_from_file("./save_data/clear_screen.txt");
    let text_foreground_color = read_to_string("./save_data/text_foreground_color.txt").expect("could not read from ./save_data/text_foreground_color.txt");
    let text_background_color = read_to_string("./save_data/text_background_color.txt").expect("could not read from ./save_data/text_background_color.txt");
    let mut game_vars = GameVars {
        total_gained_points,
        points,
        wait_board_print,
        wait_board_print_reduction,
        owned_shapes,
        clear_screen,
        text_foreground_color,
        text_background_color,
    };
    game_time::run_game_time();
    help_scene(&mut game_vars);
}

fn print_board(board: &mut BoardVars, game_vars: &GameVars) {
    for l in 0..board.length {
        for w in 0..board.width {
            let character_to_print = || -> char {
                for i in 0..board.items.len() {
                    if board.items[i].is_same_pos((l, w)) {
                        return board.items[i].character;
                    }
                }
                '#'
            };
            print!("{}", give_str_color_code(format!("{}", character_to_print()).as_str(), game_vars));
        }
        println!();
    }
}

fn board_scene(game_vars: &mut GameVars) {
    let mut rng = rand::thread_rng();
    let instance_i32: i32 = rng.r#gen();
    let instance_string = instance_i32.to_string();
    write("./save_data/board_scene_instance.txt", &instance_string).expect("could not write to ./save_data/board_scene_instance.txt");
    let mut board = BoardVars {
        length: 15,
        width: 30,
        items: Vec::new(),
    };
    let mut rng = thread_rng();
    let random_file_path = game_vars.owned_shapes.choose(&mut rng).unwrap().clone();
    let mut shape = shapes::new_shape(random_file_path);
    shape.next(&mut board);
    loop {
        let instance_string_from_file = read_to_string("./save_data/board_scene_instance.txt")
            .expect("could not read from ./save_data/board_scene_instance.txt");
        if instance_string_from_file != instance_string {
            println!("Detected more than one instance of board_scene open at a time. closing this one");
            return
        }
        if game_vars.clear_screen {clear().expect("failed to clear screen");}
        println!("{}", game_vars.points);
        print_board(&mut board, &game_vars);
        let mut spawn_next =  0;
        for item in &mut *board.items {
            item.move_current_pos_down(board.length);
            if item.completed() {
                spawn_next += 1;
            }
        }
        if spawn_next > 0 {
            for _i in 0..spawn_next {
                if !shape.next(&mut board) {
                    game_vars.points += shape.point_payout;
                    game_vars.total_gained_points += shape.point_payout;
                    save_game(game_vars);
                    board_scene(game_vars);
                }
            }
        }
        sleep(Duration::from_millis(game_vars.wait_board_print - (game_vars.wait_board_print_reduction as u64 - 1)));
    }
}

fn handle_user_input(game_vars: &mut GameVars) {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();
    
    match user_input.as_str() {
        "go" => {board_scene(game_vars); return},
        "shop" => {shop_scene(game_vars); return},
        "help" => {help_scene(game_vars); return},
        "stats" => {stats_scene(game_vars); return},
        "reset_save" => {reset_save_to_default(game_vars)},
        "exit" => {return},
        _ => {},
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    game_vars.clear_screen = true;
                } else if value == "false" {
                    game_vars.clear_screen = false;
                }
                save_game(game_vars);
            },
            "text_color" => {
                if game_vars.change_text_foreground_color(value) {
                    save_game(game_vars);
                }
            },
            "text_background_color" => {
                if game_vars.change_text_background_color(value) {
                    save_game(game_vars);
                }
            },
            _ => {},
        }
    }
    help_scene(game_vars);
}

fn shop_scene(game_vars: &mut GameVars) {
    if game_vars.clear_screen {clear().expect("failed to clear screen");}

    println!("{}", give_str_color_code("Type the number corresponding to the shop item you want to buy to purchase it", game_vars));
    println!("{}", give_str_color_code(format!("Points: {}", game_vars.points).as_str(), game_vars));
    println!("{}", give_str_color_code(format!("1 - Reduce wait_board_print time: {}", game_vars.wait_board_print_reduction * 10).as_str(), game_vars));
    println!("{}", give_str_color_code("Shapes", game_vars));
    let shapes_vec = shapes::get_unowned_shapes_directory_name_points();
    for i in 0..shapes_vec.len() {
        let split_file_extension_shape_name: Vec<&str> = shapes_vec[i].1.split('.').collect();
        println!("{}", give_str_color_code(format!("{} - {}: {}", i + 2, split_file_extension_shape_name[0], shapes_vec[i].2 * 2).as_str(), game_vars));
    }

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();
    
    match user_input.as_str() {
        "go" => {board_scene(game_vars); return},
        "shop" => {shop_scene(game_vars); return},
        "help" => {help_scene(game_vars); return},
        "stats" => {stats_scene(game_vars); return},
        "reset_save" => {reset_save_to_default(game_vars)},
        "exit" => {return},
        "1" => {if game_vars.points >= game_vars.wait_board_print_reduction * 10 {
            game_vars.points -= game_vars.wait_board_print_reduction * 10;
            game_vars.wait_board_print_reduction += 10;
        }}
        _ => {}
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    game_vars.clear_screen = true;
                } else if value == "false" {
                    game_vars.clear_screen = false;
                }
            },
            "text_color" => {
                if game_vars.change_text_foreground_color(value) {
                    save_game(game_vars);
                }
            },
            "text_background_color" => {
                if game_vars.change_text_background_color(value) {
                    save_game(game_vars);
                }
            },
            _ => {},
        }
    }

    for j in 0..shapes_vec.len() {
        if user_input == (j + 2).to_string() && game_vars.points >= shapes_vec[j].2 * 2 {
            game_vars.points -= shapes_vec[j].2 * 2;
            let file_path = format!("./shape_files/{}/shape_data.txt", shapes_vec[j].0);
            let file_path_expect = format!("./shape_files/{}/shape_data.txt", shapes_vec[j].0);
            let shape_data_write = format!("name={}\npoints={}\nowned=true", shapes_vec[j].1, shapes_vec[j].2);
            write(file_path, shape_data_write.as_bytes()).expect(&file_path_expect);
            game_vars.owned_shapes.push(shapes_vec[j].1.clone());
            break
        }
    }
    
    save_game(game_vars);
    shop_scene(game_vars);
}

fn help_scene(game_vars: &mut GameVars) {
    if game_vars.clear_screen {clear().expect("failed to clear screen");}
    println!("{}", give_str_color_code("type 'shop' to enter the shop", game_vars));
    println!("{}", give_str_color_code("type 'help' to enter this interface", game_vars));
    println!("{}", give_str_color_code("type 'exit' to exit the program", game_vars));
    println!("{}", give_str_color_code("type 'stats' to enter stats interface", game_vars));
    println!("{}", give_str_color_code("type 'reset_save' to reset all saved data", game_vars));
    println!("{}", give_str_color_code("type 'go' to start game. saves automatically. ctrl+C to exit. will have to re-run game", game_vars));
    println!("{}", give_str_color_code("type 'clear_screen=value'; with value being true or false to change if the screen should clear", game_vars));
    println!("{}", give_str_color_code("type 'text_color=value'; with value being black, red, green, yellow, blue, magenta, cyan, white or default to change text color", game_vars));
    println!("{}", give_str_color_code("type 'text_background_color=value'; with value being the same as text_color to change text background color", game_vars));
    handle_user_input(game_vars);
}

fn stats_scene(game_vars: &mut GameVars) {
    if game_vars.clear_screen {clear().expect("failed to clear screen");}

    println!("{}", give_str_color_code(format!("Points: {}", game_vars.points).as_str(), game_vars));
    
    println!("{}", give_str_color_code(format!("Total points earned: {}", game_vars.total_gained_points).as_str(), game_vars));
    
    print!("{}", give_str_color_code("Owned shapes: ", game_vars));
    for name in &game_vars.owned_shapes {
        let split_file_extension_name: Vec<&str> = name.split('.').collect(); 
        print!("{}", give_str_color_code(format!("{}, ", split_file_extension_name[0]).as_str(), game_vars));
    }
    println!();

    let time_played = game_time::get_game_time_from_file();
    println!("{}", give_str_color_code(format!("Days: {} Hours: {} Minutes: {}", time_played.days, time_played.hours, time_played.minutes).as_str(), game_vars));

    handle_user_input(game_vars);
}

fn save_game(game_vars: &mut GameVars) {
    let dir_creation = create_dir("./save_data");
    match dir_creation {
        Result::Ok(_o) => {},
        Result::Err(e) => {
            match e.kind() {
                io::ErrorKind::AlreadyExists => {},
                _ => {println!("{}", e)},
            }
        }
    }
    for var in game_vars.get_save_vars() {
        match var {
            SaveValue::Valuei32((s, v)) => {
                let file_path = String::from("./save_data/") + &s;
                let save_file = File::create(file_path);
                match save_file {
                    Result::Ok(mut file) => {
                        file.write_all(&v.to_string().as_bytes()).unwrap();
                    },
                    Result::Err(e) => {println!("{}", e)},
                }
            },
            SaveValue::Valueu64((s, v)) => {
                let file_path = String::from("./save_data/") + &s;
                let save_file = File::create(file_path);
                match save_file {
                    Result::Ok(mut file) => {
                        file.write_all(&v.to_string().as_bytes()).unwrap();
                    },
                    Result::Err(e) => {println!("{}", e)},
                }
            },
            SaveValue::Valuebool((s, v)) => {
                let file_path = String::from("./save_data/") + &s;
                let save_file = File::create(file_path);
                match save_file {
                    Result::Ok(mut file) => {
                        file.write_all(&v.to_string().as_bytes()).unwrap();
                    },
                    Result::Err(e) => {println!("{}", e)},
                }
            },
            SaveValue::ValueString((s, v)) => {
                let file_path = String::from("./save_data/") + &s;
                let save_file = File::create(file_path);
                match save_file {
                    Result::Ok(mut file) => {
                        file.write_all(&v.as_bytes()).unwrap();
                    },
                    Result::Err(e) => {println!("{}", e)},
                }
            },
        }
    }
}

fn reset_save_to_default(game_vars: &mut GameVars) {
    print!("{}", give_str_color_code("Are you sure you want to reset all save data? Type 'yes' to confirm: ", game_vars));
    io::stdout().flush().unwrap();
    
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();

    if user_input == "yes" {
        write("./save_data/total_gained_points.txt", "0".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/points.txt", "0".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/wait_board_print.txt", "1000".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/wait_board_print_reduction.txt", "1".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/clear_screen.txt", "false").expect("failed to write to file in reset_save_to_default");
        let shape_directories = read_to_string("./shape_files/shape_directories.txt").expect("./shape_files/shapes_directories.txt");
        for directory in shape_directories.lines() {
            if directory.trim() == "" {continue}
            if directory == "circle" {continue}
            let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data_expect_msg = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data = read_to_string(shape_data_path).expect(&shape_data_expect_msg);
            let mut shape_name = "";
            let mut shape_points = "";
            for line in shape_data.lines() {
                let trimmed_line = line.trim();
                if trimmed_line == "" {continue}
                let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
                let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
                match key {
                    "name" => {shape_name = value;}
                    "points" => {shape_points = value;}
                    _ => {}
                }
            }
            let write_contents = format!("name={}\npoints={}\nowned=false", shape_name, shape_points);
            write(shape_data_expect_msg, write_contents).expect("could not write to file in reset_save_to_default");
        }
        game_vars.owned_shapes = shapes::get_owned_shapes_directories();
        game_vars.points = 0;
        game_vars.total_gained_points = 0;
        game_vars.wait_board_print = 1000;
        game_vars.wait_board_print_reduction = 1;
        game_vars.clear_screen = false;
    }
    help_scene(game_vars);
}

fn give_str_color_code(str: &str, game_vars: &GameVars) -> String {
    format!("\x1b[{};{}m{}\x1b[0m", game_vars.text_foreground_color, game_vars.text_background_color, str)
}