use std::sync::Mutex;

pub fn machine_learning(byte: &[u8]) {
    //バイト同士の連続性を調べる
    //1バイトの値をvecに保存していく
    for i in 0..byte.len().saturating_sub(1) {
        //その値を取り出す
        let this_word = byte[i];

        println!("{}", this_word);

        //その次の値を取り出す
        let next_word = byte[i + 1];

        //それらをVecに保存する
        let mut this_vec = Vec::new();

        this_vec.push(this_word);
        this_vec.push(next_word);

        let mut dict = DICTIONARY.lock().unwrap();

        //newの引数考える
        dict.push(Dictionary::new());

        //このループ処理が動いてない
        //dictからその値があるか調べる
        for count in 0..dict.len() {
            let mut loop_flag = true;
            let mut byte_count = 1;

            println!("{}", loop_flag);

            while loop_flag == true {
                //DICTIONARYに同じ値が登録されているかを調べる
                if dict[count].between_words.clone() != this_vec {
                    //登録されていない場合、登録して終了
                    if count == dict.len() {
                        dict.push(Dictionary::new(this_vec.clone()));
                    }
                    loop_flag = false;
                } else {
                    //登録されている場合、num_of_occurrencesを+1して次の文字が登録されているかを調べる
                    dict[count].num_of_occurrences += 1;
                    byte_count += 1;
                    this_vec.push(byte[i + byte_count]);
                }
            }
        }
    }
    println!("{}", DICTIONARY.lock().unwrap().len());
}

//つながりは辞書に保存する

//辞書にはつながり、つながりの現れた回数を保存する
#[derive(Clone)]
struct Dictionary {
    between_words: Vec<u8>,
    num_of_occurrences: usize,
}

impl Dictionary {
    fn new(vec_data: Vec<u8>) -> Self {
        //初期値を登録
        Self {
            between_words: vec_data,
            num_of_occurrences: 1,
        }
    }
}

static DICTIONARY: Mutex<Vec<Dictionary>> = Mutex::new(Vec::new());
