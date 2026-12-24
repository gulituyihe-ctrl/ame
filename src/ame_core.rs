use std::sync::Mutex;

pub fn machine_learning(byte: &[u8]) {
    //バイト同士の連続性を調べる
    //1バイトの値をvecに保存していく
    for i in 0..byte.len().saturating_sub(1) {
        //現在学習する文字列
        let mut this_vec = byte_return_vec(byte, i);
        let mut dict = DICTIONARY.lock().unwrap();

        if dict.len() <= 0 {
            dict.push(Dictionary::new(this_vec));
        } else {
            let mut loop_flag = true;

            //調べているつながりの文字数
            let mut byte_count = 2;

            while loop_flag == true {
                if search_ufe(dict.clone(), this_vec.clone()) {
                    //すでにthis_vecの値が登録されている場合の処理
                    for count in 0..dict.len() {
                        if dict[count].between_words == this_vec {
                            dict[count].num_of_occurrences += 1;
                            let mut tv = this_vec.clone();
                            tv.pop();

                            //関係値の出現回数を一回増やす
                            for c in 0..dict.len() {
                                if dict[c].between_words == tv {
                                    dict[c].relationship_value[return_relationship_value(
                                        count,
                                        dict[c].relationship_value.clone(),
                                    )
                                    .clone()]
                                    .clone()
                                    .1 += 1;
                                }
                            }

                            byte_count += 1;
                            if i + byte_count - 1 < byte.len() {
                                this_vec.push(byte[i + byte_count - 1]);
                            } else {
                                loop_flag = false;
                            }
                            break;
                        }
                    }
                } else {
                    //登録されていない場合の処理
                    dict.push(Dictionary::new(this_vec.clone()));
                    for count in 0..dict.len() {
                        //1つ前の値を調べる
                        let mut tv = this_vec.clone();
                        tv.pop();
                        if dict[count].between_words == tv {
                            if !serch_relationship_value(
                                dict.len() - 1,
                                dict[count].relationship_value.clone(),
                            ) {
                                let c = dict.len() - 1;
                                dict[count].relationship_value.push((c.clone(), 1));
                                let dict_re = dict[count].relationship_value.len();
                                dict[count].relationship_value[dict_re - 1].1 = 1;
                            }
                        }
                    }
                    loop_flag = false;
                }
            }
        }
    }
}

fn byte_return_vec(byte: &[u8], i: usize) -> Vec<u8> {
    //その値を取り出す
    let this_word = byte[i];

    //それをVecに保存する
    let mut this_vec = Vec::new();

    this_vec.push(this_word);

    this_vec
}

//dictの数だけ値を調べて登録されているかどうかをboolで返す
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
    let mut txt = text.as_bytes().to_vec();

    //ラベル付きループを使って実装
    'prediction: loop {
        let mut dict = DICTIONARY.lock().unwrap();
        //文字の並びから一番頻度の高いつながりを辞書から選ぶ
        for i in 0..dict.len() {
            if dict[i].between_words.clone() != txt.clone() {
                //辞書に登録されていない場合
                //その文字列で機械学習を行う
                for _ in 0..txt.len() {
                    machine_learning(&txt.clone());
                }
                let dcount = dict.len() - 1;
                //辞書の現時点の最後の要素を返す
                return Some(dict[dcount].clone());
            } else {
                //辞書に登録されている場合
                //辞書の要素にrelationship_valueがあるかどうかを調べる
                if dict[i].relationship_value.len() > 0 {
                    //relationship_valueがある場合
                    //relationship_valueの要素から出現率の一番高いものを選ぶ
                    let a =
                        select_appearance_relationship_value(dict[i].relationship_value.clone());
                    txt = dict[a].between_words.clone();
                    continue 'prediction;
                } else {
                    //relationship_valueがない場合
                    return Some(dict[i].clone());
                }
            }
        }
    }
    /*
    //文字の並びから一番頻度の高いつながりを辞書から選ぶ
    for i in 0..txt.len() {
        let mut text: Vec<u8> = vec![];
        //文字の並びから次の文字を予測する
        for i2 in i..txt.len() {
            text.push(txt[i2]);
        }
        let word_vec = choice_word(&text);
        let mut dict = DICTIONARY.lock().unwrap();
        if word_vec.len() <= 0 {
            return word_vec
                .iter()
                .map(|&index| &dict[index.0])
                .max_by_key(|word| word.num_of_occurrences)
                .cloned();
        } else {
            //関係値の出現回数が一番高い値になっている要素を選ぶ

        }
    }
    None
    */
}

//配列番号とrelationship_valueの中の配列から関係値にその値が含まれているかを調べる
fn serch_relationship_value(index: usize, relationship_value: Vec<(usize, usize)>) -> bool {
    for i in 0..relationship_value.len() {
        if relationship_value[i].0 == index {
            return true;
        }
    }
    false
}

//relationship_valueのboolではなく配列番号を返す
fn return_relationship_value(index: usize, relationship_value: Vec<(usize, usize)>) -> usize {
    for i in 0..relationship_value.len() {
        if relationship_value[i].0 == index {
            return i;
        }
    }
    return relationship_value.len() + 1;
}

//その内容から始まる文字の関係値を探す
fn choice_word(txt: &[u8]) -> Vec<(usize, usize)> {
    let dict = DICTIONARY.lock().unwrap();
    let mut relationship_value: Vec<(usize, usize)> = vec![];
    for i in 0..dict.len() - 1 {
        let between_words = dict[i].between_words.clone();
        if between_words == txt {
            relationship_value = dict[i].relationship_value.clone();
        }
    }
    relationship_value
}

//relationship_valueの出現数が一番多いものを返す
fn select_appearance_relationship_value(relationship_value: Vec<(usize, usize)>) -> usize {
    let mut max = 0;
    for i in 0..relationship_value.len() {
        if max <= relationship_value[i].1 {
            max = relationship_value[i].1;
        }
    }
    max
}

//つながりは辞書に保存する

//辞書にはつながり、つながりの現れた回数を保存する
#[derive(Clone)]
pub struct Dictionary {
    pub between_words: Vec<u8>,
    num_of_occurrences: usize,
    //関係値とそれが何度現れたかを同時に書いておく
    relationship_value: Vec<(usize, usize)>,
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
