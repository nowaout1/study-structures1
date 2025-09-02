use crate::utils::{clear_terminal, input_with_label};

fn main() {
    loop {
        clear_terminal();

        println!("Задача 1 (вариант 2)");
        println!("");
        println!("Введите номер упражнения из списка ниже, чтобы перейти к нему:");
        println!("- Упражнение 1 (массивы)");
        println!("- Упражнение 2 (строки)");
        println!("- Упражнение 3 (односвязные списки)");
        println!("");
        println!("Введите 'q', чтобы выйти");
        println!("");

        let user_choice = input_with_label("Ввод").expect("Ошибка ввода");

        match user_choice.to_ascii_lowercase().trim() {
            "q" => break,
            "1" => exercise1::run().expect("Ошибка операций ввода/вывода"),
            "2" => exercise2::run().expect("Ошибка операций ввода/вывода"),
            "3" => exercise3::run().expect("Ошибка операций ввода/вывода"),
            _ => continue,
        }
    }
}

mod exercise1 {
    // Вариант 2
    //
    // Дан одномерный целочисленный массив порядка N.
    // Найдите сумму отрицательных элементов массива.
    // Если таких элементов нет, вернуть значение 0.

    use std::ops::Range;

    use crate::utils::{clear_terminal, input_with_label};

    pub fn run() -> std::io::Result<()> {
        loop {
            clear_terminal();

            println!("Введите номер варианта программы");
            println!("1. Ручной ввод чисел");
            println!("2. Ввод размера массива из случайных чисел");
            println!("");
            println!("Введите 'q', чтобы вернуться");
            println!("");

            let user_choice = input_with_label("Ввод")?;

            let nums = match user_choice.to_ascii_lowercase().trim() {
                "q" => break,
                "1" => get_numbers_from_user()?,
                "2" => generate_random_numbers_by_size_and_range_from_user()?,
                _ => continue,
            };

            println!("");
            println!("Дан массив чисел: {nums:#?}");
            println!(
                "Сумма отрицательных элементов массива: {}",
                sum_of_negative_numbers(&nums)
            );
            println!("");

            input_with_label("Нажмите Enter, чтобы продолжить")?;
        }

        Ok(())
    }

    fn get_numbers_from_user() -> std::io::Result<Vec<f32>> {
        loop {
            let user_input = input_with_label("Введите числа через пробел")?;

            let nums = user_input
                .split_ascii_whitespace()
                .filter_map(|n| n.parse::<_>().ok())
                .collect::<Vec<_>>();

            match nums.is_empty() {
                true => println!("Введите хотя бы одно число"),
                false => break Ok(nums),
            }
        }
    }

    fn generate_random_numbers_by_size_and_range_from_user() -> std::io::Result<Vec<f32>> {
        let size = get_number_from_user_with_label("Введите размер массива")?;
        let min = get_number_from_user_with_label::<f32>("Введите минимальное значение")?;
        let max = get_number_from_user_with_label::<f32>("Введите максимальное значение")?;
        let nums = generate_random_numbers_by_size_and_range(size, min..max);

        Ok(nums)
    }

    fn get_number_from_user_with_label<T>(label: &'static str) -> std::io::Result<T>
    where
        T: std::str::FromStr,
    {
        loop {
            let user_input = input_with_label(label)?;

            match user_input.trim().parse::<_>() {
                Ok(size) => break Ok(size),
                _ => println!("Введёно не корректное число"),
            }
        }
    }

    fn generate_random_numbers_by_size_and_range(size: usize, range: Range<f32>) -> Vec<f32> {
        (0..size)
            .into_iter()
            .map(|_| rand::random_range(range.clone()))
            .collect::<_>()
    }

    #[inline]
    fn sum_of_negative_numbers(nums: &[f32]) -> f32 {
        nums.iter().filter(|n| n.is_sign_negative()).sum()
    }
}

mod exercise2 {
    // Вариант 2
    //
    // Является ли строка идентификатором
    // Определить, является ли введенное слово идентификатором,
    // т.е. начинается ли оно с английской буквы в любом регистре
    // или знака подчеркивания и не содержит других символов,
    // кроме букв английского алфавита (в любом регистре), цифр и знака подчеркивания.

    pub fn run() -> std::io::Result<()> {
        Ok(())
    }
}

mod exercise3 {
    pub fn run() -> std::io::Result<()> {
        Ok(())
    }
}

mod utils {
    use std::io;

    pub fn input_with_label(label: &'static str) -> Result<String, io::Error> {
        use std::io::Write;

        print!("{label}: ");
        io::stdout().flush()?;

        input()
    }

    pub fn input() -> Result<String, io::Error> {
        let mut buf = String::new();

        io::stdin().read_line(&mut buf)?;

        Ok(buf)
    }

    #[inline]
    pub fn clear_terminal() {
        print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
    }
}
