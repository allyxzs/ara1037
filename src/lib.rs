//! Regional solar atlas core (indicative demo data, no external crates).
pub const PORT: u16 = 10370;
#[derive(Clone, Copy, Debug)]
pub struct Region { pub code: &'static str, pub irradiation: f64, pub avg_temp_c: f64 }
pub const REGIONS: [Region; 5] = [
    Region { code: "NE", irradiation: 5.9, avg_temp_c: 27.0 },
    Region { code: "CW", irradiation: 5.4, avg_temp_c: 25.0 },
    Region { code: "SE", irradiation: 5.1, avg_temp_c: 22.0 },
    Region { code: "N", irradiation: 4.8, avg_temp_c: 28.0 },
    Region { code: "S", irradiation: 4.5, avg_temp_c: 19.0 },
];
#[derive(Clone, Debug)]
pub struct Lookup { pub region: &'static str, pub irradiation: f64, pub avg_temp_c: f64,
    pub performance_ratio: f64, pub monthly_per_kwp: f64, pub monthly_kwh: f64,
    pub annual_kwh: f64, pub rank: usize }
pub fn lookup(region: &str, kwp: f64) -> Result<Lookup, String> {
    if !(0.1..=1000.0).contains(&kwp) { return Err("kwp must be between 0.1 and 1000".into()); }
    let r = REGIONS.iter().find(|r| r.code == region)
        .ok_or_else(|| "region must be NE, N, CW, SE or S".to_string())?;
    let pr = 0.82 - 0.003 * (r.avg_temp_c - 25.0);
    let per_kwp = r.irradiation * 30.0 * pr;
    let rank = REGIONS.iter().filter(|x| x.irradiation > r.irradiation).count() + 1;
    Ok(Lookup { region: r.code, irradiation: r.irradiation, avg_temp_c: r.avg_temp_c,
        performance_ratio: (pr*1000.0).round()/1000.0,
        monthly_per_kwp: (per_kwp*10.0).round()/10.0,
        monthly_kwh: (per_kwp*kwp*10.0).round()/10.0,
        annual_kwh: (per_kwp*kwp*12.0*10.0).round()/10.0, rank })
}
pub fn lookup_json(l: &Lookup) -> String {
    format!("{{\"region\":\"{}\",\"irradiation_kwh_m2_day\":{},\"avg_temperature_c\":{},\"performance_ratio\":{},\"monthly_kwh_per_kwp\":{},\"estimated_monthly_kwh\":{},\"estimated_annual_kwh\":{},\"rank_of_5\":{}}}",
        l.region, l.irradiation, l.avg_temp_c, l.performance_ratio, l.monthly_per_kwp, l.monthly_kwh, l.annual_kwh, l.rank)
}
pub fn demo_json() -> String {
    format!("{{\"agent\":\"ara1037\",\"reference_date\":\"2026-12-17\",\"input\":{{\"kwp\":5,\"region\":\"NE\"}},\"result\":{}}}",
        lookup_json(&lookup("NE", 5.0).unwrap()))
}
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1037\",\"porta\":{}}}", PORT) }
pub fn grafico_svg() -> String {
    let mut bars = String::new();
    for (i, r) in REGIONS.iter().enumerate() {
        let h = 260.0 * r.irradiation / 5.9; let x = 70 + i * 160;
        bars += &format!("<rect x=\"{}\" y=\"{:.1}\" width=\"96\" height=\"{:.1}\" rx=\"10\" fill=\"#f5c542\"/>", x, 330.0-h, h);
        bars += &format!("<text x=\"{}\" y=\"358\" fill=\"#c7d2e2\" font-size=\"18\" text-anchor=\"middle\">{}</text>", x+48, r.code);
        bars += &format!("<text x=\"{}\" y=\"{:.1}\" fill=\"#fff\" font-size=\"16\" text-anchor=\"middle\">{:.1}</text>", x+48, 318.0-h, r.irradiation);
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 400\"><rect width=\"880\" height=\"400\" fill=\"#0b0f16\"/><text x=\"40\" y=\"42\" fill=\"#fff\" font-size=\"24\" font-family=\"sans-serif\">ARA 1037 — irradiation by region (kWh/m²/day)</text>{}</svg>\n", bars)
}
/// Tiny JSON field extractors (flat objects only; enough for our API).
pub fn json_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key); let i = body.find(&pat)? + pat.len();
    let rest = &body[i..]; let colon = rest.find(':')?; let rest = rest[colon+1..].trim_start();
    let rest = rest.strip_prefix('"')?; let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
pub fn json_num(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key); let i = body.find(&pat)? + pat.len();
    let rest = &body[i..]; let colon = rest.find(':')?;
    let rest = rest[colon+1..].trim_start();
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.'|'-'|'e'|'E'|'+')).collect();
    num.parse().ok()
}
