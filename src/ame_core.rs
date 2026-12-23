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
                            //1つ前の値との関係値に登録されているかを調べる
                            if !serch_relationship_value(
                                dict.len() - 1,
                                dict[count].relationship_value.clone(),
                            ) {
                                //登録先が全部同じ値になっているらしい
                                let c = dict.len();
                                dict[count].relationship_value.push(c - 1);
                            }
                            loop_flag = false;
                        }
                    } else {
                        //登録されている場合、num_of_occurrencesを+1して次の文字が登録されているかを調べる
                        dict[count].num_of_occurrences += 1;
                        byte_count += 1;
                        if i + byte_count - 1 < byte.len() {
                            this_vec.push(byte[i + byte_count - 1]);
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

    for c in 0..dict.len() {
        if dict[c].between_words == this_vec {
            bl = true;
            break;
        }
    }
    bl
}

//辞書から次に来る文字を予測する
pub fn prediction_word(text: &str) -> Option<Dictionary> {
    let txt = text.as_bytes();

    //文字の並びから一番頻度の高いつながりを辞書から選ぶ
    for i in 0..txt.len() - 1 {
        let mut text: Vec<u8> = vec![];
        //文字の並びから次の文字を予測する
        for i2 in i..txt.len() {
            text.push(txt[i2]);
        }
        let word_vec = choice_word(&text);
        let mut dict = DICTIONARY.lock().unwrap();
        if word_vec.len() <= 0 {
            continue;
        }
        return word_vec
            .iter()
            .map(|&index| &dict[index])
            .max_by_key(|word| word.num_of_occurrences)
            .cloned();
    }
    None
}

//配列番号とrelationship_valueの中の配列から関係値にその値が含まれているかを調べる
fn serch_relationship_value(index: usize, relationship_value: Vec<usize>) -> bool {
    for i in relationship_value.iter() {
        if *i == index {
            return true;
        }
    }
    false
}

//その内容から始まる文字の関係値を探す
fn choice_word(txt: &[u8]) -> Vec<usize> {
    let mut dict = DICTIONARY.lock().unwrap();
    let mut relationship_value: Vec<usize> = vec![];
    for i in 0..dict.len() - 1 {
        let between_words = dict[i].between_words.clone();
        if between_words == txt {
            relationship_value = dict[i].relationship_value.clone();
        }
    }
    relationship_value
}

//つながりは辞書に保存する

//辞書にはつながり、つながりの現れた回数を保存する
#[derive(Clone)]
pub struct Dictionary {
    pub between_words: Vec<u8>,
    num_of_occurrences: usize,
    relationship_value: Vec<usize>,
}

impl Dictionary {
    fn new(vec_data: Vec<u8>) -> Self {
        //初期値を登録
        Self {
            between_words: vec_data,
            num_of_occurrences: 1,
            relationship_value: vec![],
        }
    }
}

static DICTIONARY: Mutex<Vec<Dictionary>> = Mutex::new(Vec::new());
