use std::sync::Mutex;

fn machine_learning(byte: &[u8]) {
    //バイト同士の連続性を調べる
    //1バイトの値をvecに保存していく
    for i in 0..byte.len() {
        //その値を取り出す
        let this_word = byte[i];

        //その次の値を取り出す
        let next_word = byte[i + 1];

        //それらをVecに保存する
        let mut this_vec = Vec::new();

        this_vec.push(this_word);
        this_vec.push(next_word);

        for count in 0..DICTIONARY.lock().unwrap().len() {
            //DICTIONARYに同じ値が登録されているかを調べる

            //登録されていない場合、登録して終了

            //登録されている場合、num_of_occurrencesを+1して次の文字が登録されているかを調べる
        }
    }
}

//つながりは辞書に保存する

//辞書にはつながり、つながりの現れた回数を保存する
struct Dictionary {
    between_words: Vec<u8>,
    num_of_occurrences: usize,
}

static DICTIONARY: Mutex<Vec<Dictionary>> = Mutex::new(Vec::new());
