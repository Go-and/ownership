fn main() {
    // Владение - ключевая концепция Rust
    
    let s1 = String::from("hello");
    let s2 = s1; // s1 больше не валидна - перемещение (move)
    // println!("{}", s1); // Это вызовет ошибку компиляции!
    println!("{}", s2);
    
    // Клонирование для создания глубокой копии
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3: {}, s4: {}", s3, s4);
    
    // Заимствование (borrowing)
    let text = String::from("Rust");
    let length = calculate_length(&text);
    println!("Длина '{}' равна {}", text, length);
    
    // Изменяемое заимствование
    let mut message = String::from("Hello");
    change_string(&mut message);
    println!("Измененная строка: {}", message);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change_string(s: &mut String) {
    s.push_str(", World!");
}