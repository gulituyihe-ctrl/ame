use crate::bpe_text::text_to_llm;

mod ame_core;
mod bpe_text;
mod scraping;

fn main() {
    //transform
    //BPEを使った日本語分割

    //日本語をutf-8の数列のイテレータに変換してaiへ送る
    text_to_llm("Hello,world");

    match ame_core::prediction_word("H") {
        Some(word) => {
            println!("{}", std::str::from_utf8(&word.between_words).unwrap());
        }
        None => println!("error"),
    };
}
