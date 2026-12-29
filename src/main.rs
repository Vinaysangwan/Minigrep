use std::{env::args, fs, io};

fn main() -> io::Result<()> {
    let mut args = args().skip(1);

    let Some(word) = args.next() else {
        println!("Provide a word to search");
        return Ok(());
    };

    let Some(file_path) = args.next() else {
        println!("Provide a file name");
        return Ok(());
    };

    let data = match fs::read_to_string(&file_path) {
        Ok(data) => data,
        Err(e) => {
            println!("Failed to Open the file [{}]: {}", file_path, e);
            return Ok(());
        }
    };

    let search_vec = search(&word, &data);
    if search_vec.is_empty() {
        println!("'{}' is not found in the file '{}'", word, file_path);
        return Ok(());
    }

    for (number, line) in search_vec {
        println!("Line [{}]: {}", number, line);
    }

    Ok(())
}

fn search<'a>(query: &str, content: &'a str) -> Vec<(usize, &'a str)> {
    content
        .lines()
        .enumerate()
        .filter(|&(_, line)| line.contains(query))
        .map(|(i, line)| (i+1, line))
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn find_matching_lines() {
        let content = "Buy milk\nLearn rust\nMore rust";
        assert_eq!(
            search("rust", content),
            vec![(2, "Learn rust"), (3, "More rust")]
        );
    }

    #[test]
    fn return_empty_when_nothing_matches() {
        let content = "Buy milk\nLearn rust\nMore rust";
        assert_eq!(
            search("python", content),
            vec![]
        );
    }
}
