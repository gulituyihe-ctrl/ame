use std::sync::Mutex;

pub fn machine_learning(byte: &[u8]) {
    //バイト同士の連続性を調べる
    //1バイトの値をvecに保存していく
    for i in 0..byte.len().saturating_sub(1) {
        let mut this_vec = byte_return_vec(byte, i);
        let mut dict = DICTIONARY.lock().unwrap();

        if dict.len() <= 0 {
            dict.push(Dictionary::new(this_vec));
        } else {
            let mut loop_flag = true;

            //調べているつながりの文字数
            let mut byte_count = 2;

            while loop_flag == true {
                //DICTIONARYに同じ値が登録されているかを調べる
                for count in 0..dict.len() {
                    if dict[count].between_words.clone() != this_vec {
                        //dictの数だけ値を調べて登録されているかどうかをboolで返す
                        let found = search_ufe(dict.clone(), this_vec.clone());

                        //登録されていない場合、登録して終了
                        if found == false {
                            dict.push(Dictionary::new(this_vec.clone()));
                            loop_flag = false;
                        }
                    } else {
                        //登録されている場合、num_of_occurrencesを+1して次の文字が登録されているかを調べる
                        dict[count].num_of_occurrences += 1;
                        byte_count += 1;
                        if i + byte_count - 1 <= byte.len().saturating_sub(1) {
                            this_vec.push(byte[i + byte_count]);
                        }
                    }
                }
            }
        }
    }
}

fn byte_return_vec(byte: &[u8], i: usize) -> Vec<u8> {
    //その値を取り出す
    let this_word = byte[i];

    //その次の値を取り出す
    let next_word = byte[i + 1];

    //それらをVecに保存する
    let mut this_vec = Vec::new();

    this_vec.push(this_word);
    this_vec.push(next_word);

    this_vec
}

fn search_ufe(dict: Vec<Dictionary>, this_vec: Vec<u8>) -> bool {
    let mut bl = false;

    for c in 0..dict.len() - 1 {
        if dict[c].between_words == this_vec {
            bl = true;
            break;
        }
    }
    bl
}

//辞書から次に来る文字を予測する
pub fn prediction_word(text: &str) {
    let txt = text.as_bytes();

    //文字の並びから一番頻度の高いつながりを辞書から選ぶ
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
