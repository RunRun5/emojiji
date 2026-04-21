// pub fn contain(raw_text: &String, pattern_str_vector: &Vec<char>, max_errors: usize) -> bool {
//     let mut errors : usize = 0;
//     let mut i: usize = 0;
//     let text: String = raw_text.to_lowercase();
//     //pattern: &String,
//     //let pattern_str_vector: Vec<char> = pattern.chars().collect();
//     let pattern_len: usize = pattern_str_vector.len();

//     for c in text.chars() {
//     if i >= pattern_len-1 {println!("errorz:{}; n:{}",errors,i); return true;}
//         if c == pattern_str_vector[i] {
//             i+=1;
//         } else if i>0 {
//             if c.is_whitespace() {

//             } else {
//                 errors +=1;
//                 i+=1;
//             }
//             if errors > max_errors {
//                 errors = 0;
//                 i = 0;
//             }
//         }
//     }
//     return false;
// }
use rand::Rng;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Recipe {
    pub id: usize,
    pub name: String,
    pub meal_time: Vec<u8>,
    pub meal_type: Vec<u8>,
    pub description: String
}

pub fn contain_errors(raw_text: &String, pattern_chars: &Vec<char>, max_errors: u16) -> u16 {
    let mut min_errors: u16 = max_errors;
    let text_chars: Vec<char> = raw_text.to_lowercase() .chars().collect();
    let text_len: usize = text_chars.len();
    let pattern_len: usize = pattern_chars.len();
    
    if pattern_chars.len() == 0 {return min_errors;}
    if text_chars.len() == 0 {return min_errors;}

    for i in 0..=text_len.saturating_sub(pattern_len) {
        if text_chars[i] == pattern_chars[0] {
            let slice = &text_chars[i..];
            
            let errors = get_errors(slice, pattern_chars, max_errors);
            if errors < min_errors {min_errors = errors}
        }
    }

    //println!("--min_errors:{}",min_errors);
    return min_errors;
}
fn get_errors(slice_chars: &[char], pattern_chars: &Vec<char>, max_errors: u16) -> u16 {
    let max_len: usize = slice_chars.len().min(pattern_chars.len());
    let mut errors : u16 = 0;
    
    for i in 0..max_len {
        if !(slice_chars[i] == pattern_chars[i]) {
            errors += 1;
            if errors>max_errors {break;}
        }
    }

    return errors;
}

//##------------------------ M e n u ---------------------------##\\ 

struct Meal {
    calories: u16,

}

pub fn get_menu(recipes: &Vec<Recipe>, dishes_by_mealtime: &Vec<Vec<u16>>) {
    // Get an RNG:
    //let mut rng = rand::rng();

    // Try printing a random unicode code point (probably a bad idea)!
    //println!("char: '{}'", rng.random::<char>());
    // Try printing a random alphanumeric value instead!
    //println!("alpha: '{}'", rng.sample(rand::distr::Alphanumeric) as char);

    let meal: [Meal; 5] = [
        Meal{calories:8},
        Meal{calories:12},
        Meal{calories:223},
        Meal{calories:44},
        Meal{calories:33}
    ];

	let mut hashmap: HashMap<u16, u16> = HashMap::new();
    let mut rng = rand::rng();

    for m_t in 0..5 as u16 {
        println!("time: {m_t}");
        for _ in 0..2 {
            let list: &Vec<u16> = &dishes_by_mealtime[m_t as usize];
            let r: u16 = list[ rng.random_range( 0..list.len()) ];
            let rand_result: u16 = match hashmap.get(&r) {
                None => { r }
                Some(val) => { *val }
            };
            hashmap.insert(r, match hashmap.get(&m_t) {
                None => { m_t }
                Some(val) => { *val }
            });
            //
            println!("Rand result: {}", recipes[rand_result as usize].name)
        }
    }

}

// trait Shape {
//     // У любой фрормы можно посчитать площадь.
//     fn area(&self) -> f32;
// }
// trait HasAngles: Shape {
//     // У любой фигуры с углами можно посчитать количество углов.
//     fn angles_count(&self) -> i32;
// }
// struct Rectangle {
//     x: f32,
//     y: f32,
// }
// // Прямоугольник является формой.
// impl Shape for Rectangle {
//     fn area(&self) -> f32 {
//         self.x * self.y
//     }
// }
// // Прямоугольник является фигурой с углами.
// impl HasAngles for Rectangle {
//     fn angles_count(&self) -> i32 {
//         4
//     }
// }
// struct Circle {
//     r: f32,
// }
// // Круг является формой
// impl Shape for Circle {
//     fn area(&self) -> f32 {
//         self.r.powi(2) * 3.14
//     }
// }