//! Emoji candidates via public [`Engine`] API.

mod common;

use common::{data_dir, isolate_userdict, lock_engine_tests};

fn texts(engine: &mut libpinyin::Engine, input: &str, emoji: bool) -> Vec<String> {
    engine.set_emoji_enabled(emoji);
    engine.input(input).into_iter().map(|c| c.text).collect()
}

fn engine(userdict: &str) -> libpinyin::Engine {
    isolate_userdict(userdict);
    libpinyin::Engine::from_data_dir(data_dir()).expect("load")
}

#[test]
fn emoji_follows_its_word() {
    let _lock = lock_engine_tests();
    let mut engine = engine("emoji-follows");
    for (input, word, emoji) in [("kafei", "咖啡", "☕"), ("xin", "心", "💌")] {
        let with = texts(&mut engine, input, true);
        let at = with.iter().position(|t| t == word).expect(word);
        assert_eq!(with[at + 1], emoji, "{input}: {:?}", &with[..at + 3]);
    }
}

#[test]
fn no_emoji_when_disabled() {
    let _lock = lock_engine_tests();
    let mut engine = engine("emoji-disabled");
    assert!(!texts(&mut engine, "kafei", false).iter().any(|t| t == "☕"));
}
