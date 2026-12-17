use ara1037::*;
fn keys(page: &str, lang: &str, next: Option<&str>) -> Vec<String> {
    let start = page.find(&format!("\"{}\": {{", lang)).unwrap() + lang.len() + 5;
    let rest = &page[start..];
    let block = match next { Some(n) => &rest[..rest.find(&format!("}}, \"{}\": {{", n)).unwrap()],
                             None => &rest[..rest.find("}};").unwrap()] };
    let mut out = Vec::new(); let bytes: Vec<char> = block.chars().collect(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1; let mut k = String::new();
            while j < bytes.len() && bytes[j] != '"' { k.push(bytes[j]); j += 1; }
            if j + 1 < bytes.len() && bytes[j+1] == ':' && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') { out.push(k); }
            i = j + 1;
        } else { i += 1; }
    }
    out.sort(); out
}
#[test] fn northeast_ranks_first() {
    let l = lookup("NE", 5.0).unwrap(); assert_eq!(l.rank, 1); assert!(l.monthly_kwh > 600.0);
}
#[test] fn south_yields_less_than_northeast() {
    assert!(lookup("S", 5.0).unwrap().monthly_kwh < lookup("NE", 5.0).unwrap().monthly_kwh);
}
#[test] fn scales_with_kwp() {
    let a = lookup("SE", 2.0).unwrap().monthly_kwh; let b = lookup("SE", 4.0).unwrap().monthly_kwh;
    assert!((b - 2.0*a).abs() < 0.2);
}
#[test] fn validation() { assert!(lookup("XX", 5.0).is_err()); assert!(lookup("NE", 0.0).is_err()); }
#[test] fn demo_and_grafico_deterministic() {
    assert_eq!(demo_json(), demo_json()); assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg")); assert!(health_json().contains("10370"));
}
#[test] fn trilingual_page() {
    let page = include_str!("../src/pagina.rs");
    let en = keys(page, "en", Some("pt")); let pt = keys(page, "pt", Some("es")); let es = keys(page, "es", None);
    assert_eq!(en, pt); assert_eq!(pt, es); assert!(en.len() > 25);
    for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1037-lang"] {
        assert!(page.contains(s), "missing {}", s);
    }
}
#[test] fn readmes_link_each_other() {
    let en = include_str!("../README.md"); let pt = include_str!("../README.pt-BR.md"); let es = include_str!("../README.es.md");
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md") && en.contains("demo.gif"));
    assert!(pt.contains("README.md") && es.contains("README.md"));
}
