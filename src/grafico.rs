//! Mapa SVG da ilha gerado pelo próprio código: costa recortada, mar
//! com ondas, trilha tracejada entre as paradas, X no tesouro e rosa
//! dos ventos. Determinístico byte a byte a partir da demo.

use crate::nucleo::{self, Caca};

fn px(x: i32) -> i32 {
    60 + x * 8
}
fn py(y: i32) -> i32 {
    50 + y * 5
}

pub fn mapa_svg(c: &Caca) -> String {
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"620\" viewBox=\"0 0 920 620\">\n");
    s.push_str("<rect width=\"920\" height=\"620\" fill=\"#1d5f6e\"/>\n");
    // ondas do mar
    for i in 0..28 {
        let x = 30 + (i * 137) % 860;
        let y = 24 + (i * 89) % 570;
        s.push_str(&format!(
            "<path d=\"M{x} {y} q10 -8 20 0 q10 8 20 0\" fill=\"none\" stroke=\"#7fc4c9\" stroke-width=\"2\" opacity=\"0.55\"/>\n"
        ));
    }
    // ilha (costa recortada) + praia + mata
    s.push_str("<path d=\"M150 300 L210 170 L330 105 L520 80 L700 120 L800 230 L780 400 L640 520 L420 555 L240 500 L140 410 Z\" fill=\"#e8d29a\" stroke=\"#8a6a35\" stroke-width=\"5\" stroke-linejoin=\"round\"/>\n");
    s.push_str("<path d=\"M205 300 L255 195 L355 140 L515 118 L665 152 L745 240 L725 385 L610 485 L425 512 L275 465 L195 390 Z\" fill=\"#7fae56\" stroke=\"#4e7a35\" stroke-width=\"3\" stroke-linejoin=\"round\"/>\n");
    // palmeiras e montanha
    for (x, y) in [(250, 210), (640, 200), (330, 450), (690, 420)] {
        s.push_str(&format!("<path d=\"M{x} {y} q4 -34 14 -48\" stroke=\"#6b4a26\" stroke-width=\"6\" fill=\"none\"/>\n"));
        for a in [-50, -20, 10, 40] {
            s.push_str(&format!("<path d=\"M{} {} q{} -22 {} -6\" stroke=\"#3e7a2e\" stroke-width=\"5\" fill=\"none\"/>\n", x + 14, y - 48, a / 2, a));
        }
    }
    s.push_str("<path d=\"M430 300 L500 190 L570 300 Z\" fill=\"#9a8a76\" stroke=\"#6e5f4c\" stroke-width=\"3\"/>\n");
    s.push_str("<path d=\"M478 228 L500 190 L522 228 L508 218 L500 230 L490 218 Z\" fill=\"#f4efe2\"/>\n");
    // trilha tracejada
    let pontos: Vec<String> = c.paradas.iter().map(|p| format!("{},{}", px(p.x), py(p.y))).collect();
    s.push_str(&format!(
        "<polyline points=\"{}\" fill=\"none\" stroke=\"#7a2e1d\" stroke-width=\"4\" stroke-dasharray=\"12 10\" stroke-linecap=\"round\"/>\n",
        pontos.join(" ")
    ));
    // paradas numeradas + X final
    for p in &c.paradas {
        if p.tesouro {
            let (x, y) = (px(p.x), py(p.y));
            s.push_str(&format!("<path d=\"M{} {} L{} {} M{} {} L{} {}\" stroke=\"#b3231b\" stroke-width=\"11\" stroke-linecap=\"round\"/>\n", x - 20, y - 20, x + 20, y + 20, x + 20, y - 20, x - 20, y + 20));
        } else {
            s.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"17\" fill=\"#f7ead0\" stroke=\"#7a2e1d\" stroke-width=\"3\"/>\n", px(p.x), py(p.y)));
            s.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"19\" font-weight=\"bold\" fill=\"#5d2413\">{}</text>\n", px(p.x), py(p.y) + 7, p.ordem));
        }
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#3d2c14\">{}</text>\n", px(p.x), py(p.y) + 38, nucleo::esc(&p.local)));
    }
    // rosa dos ventos / bússola
    s.push_str("<g transform=\"translate(828,92)\">\n<circle r=\"52\" fill=\"#f7ead0\" stroke=\"#8a6a35\" stroke-width=\"4\"/>\n");
    for (rot, cor) in [(0, "#b3231b"), (90, "#5d4a26"), (180, "#5d4a26"), (270, "#5d4a26")] {
        s.push_str(&format!("<path d=\"M0 -48 L9 0 L0 12 L-9 0 Z\" fill=\"{cor}\" transform=\"rotate({rot})\"/>\n"));
    }
    s.push_str("<circle r=\"7\" fill=\"#8a6a35\"/>\n<text y=\"-58\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"22\" font-weight=\"bold\" fill=\"#f7ead0\">N</text>\n</g>\n");
    // título
    s.push_str(&format!("<text x=\"460\" y=\"40\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"30\" font-weight=\"bold\" fill=\"#f7ead0\">{} — mapa da caça</text>\n", nucleo::esc(&c.tema)));
    s.push_str(&format!("<text x=\"460\" y=\"598\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"17\" fill=\"#cfe8ea\">{} paradas · {} passos de pirata · {} pontos · o X marca o tesouro</text>\n", c.paradas.len(), c.distancia_passos(), c.pontos_total()));
    s.push_str("</svg>\n");
    s
}

pub fn grafico_svg() -> String {
    mapa_svg(&nucleo::demo())
}
