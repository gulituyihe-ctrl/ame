//テキストを数値に変換してllmへ送る
pub fn text_to_llm(text: &str) {
    let txt = text.as_bytes();
    //llmへ値を送る処理
    crate::ame_core::machine_learning(txt);
}
