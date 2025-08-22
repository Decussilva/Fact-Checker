use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn verify_statement(text: &str) -> String {
    let text = text.to_lowercase();

    let known_facts = [
        "the sky is blue",
        "water boils at 100 degrees",
        "earth orbits the sun",
        "humans need oxygen",
        "plants produce oxygen",
    ];

    let false_claims = [
        "the moon is made of cheese",
        "gravity does not exist",
        "water freezes at 50 degrees",
        "the sun orbits earth",
    ];

    for claim in false_claims.iter() {
        if text.contains(claim) {
            return "false".to_string();
        }
    }

    for fact in known_facts.iter() {
        if text.contains(fact) {
            return "true".to_string();
        }
    }

    "unknown".to_string()
}
