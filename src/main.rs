use crate::bpe_text::text_to_llm;

mod ame_core;
mod bpe_text;

fn main() {
    //transform
    //BPEを使った日本語分割

    //日本語をutf-8の数列のイテレータに変換してaiへ送る
    for _ in 0..10 {
        text_to_llm("Hello,World!");
    }
    /*print!(
        "{}",
        std::str::from_utf8(&[72, 72, 101, 108, 108, 111, 44, 87, 111]).unwrap()
    );*/
    match ame_core::prediction_word("H") {
        Some(word) => {
            println!("{}", std::str::from_utf8(&word.between_words).unwrap());
        }
        None => println!("error"),
    };
}
