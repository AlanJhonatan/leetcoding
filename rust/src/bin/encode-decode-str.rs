// had to test it a lot, the main logic was kind ok and fun of doing
// but had alot of errors on handling the diff between [] & ["", "", "", ""] situations 

pub fn encode(strs: Vec<String>) -> String {
    if strs.is_empty() {
        return r"[]".to_string();
    }

    let mut encode: Vec<String> = Vec::new();

    for mut word in strs.into_iter() {
        if word.contains(r"\") {
            word = word.replace(r"\", r"\\");
        }

        if word.contains("#") {
            word = word.replace("#", r"\#");
        }

        encode.push(word);
    }

    encode.join("#")
}

pub fn decode(s: String) -> Vec<String> {
    if s == r"[]" {
        return vec![];
    }

    if s.is_empty() {
        return vec!["".to_string()];
    }

    let mut decode: Vec<String> = Vec::new();

    let mut esc: bool = false;
    let mut word: String = String::new();

    for c in s.chars() {
        // if for an escape char
        if c == '\\' && !esc {
            esc = true;
            continue;
        }

        if esc {
            word.push(c);
            esc = false;
            continue;
        }
    
        // if it is and delimiter
        if c == '#' {
            decode.push(word.clone());
            word = String::new();
            continue;
        }
        
        // should be an normal 256-char
        word.push(c);
    }

    decode.push(word);

    decode
}

fn main() {
    // let strs: Vec<String> = vec![r"Hello".to_string(),"World".to_string()];
    // let strs: Vec<String> = vec!["".to_string(), "".to_string(), "".to_string(), "".to_string()];
    // let strs: Vec<String> = vec![r"a\b".to_string()];
    let strs: Vec<String> = vec![];

    let encode_output: String = encode(strs);

    println!("encode: {}", encode_output);

    let decode_output: Vec<String> = decode(encode_output);
    println!("decode: {:?}", decode_output);
}