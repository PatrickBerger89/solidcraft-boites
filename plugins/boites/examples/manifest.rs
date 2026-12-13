//! Écrit le plugin.json du plugin : `cargo run --quiet -p boites --example boites-manifest`.

fn main() {
    print!("{}", boites::plugin_json());
}
