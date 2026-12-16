//! Núcleo do ARA 881 Caça ao Tesouro: trilha de pistas determinística
//! por semente, charadas, códigos textuais estilo QR, mapa da ilha,
//! equipes, tempo e gabarito. Só stdlib, tudo offline.

#[derive(Debug, Clone, PartialEq)]
pub struct Parada {
    pub ordem: usize,
    pub local: String,
    pub charada: String,
    pub dica: String,
    pub codigo: String,
    pub x: i32,
    pub y: i32,
    pub pontos: u32,
    pub tesouro: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Caca {
    pub tema: String,
    pub semente: u64,
    pub paradas: Vec<Parada>,
    pub equipes: Vec<String>,
    pub tempo_min: u32,
}

impl Caca {
    pub fn pontos_total(&self) -> u32 {
        self.paradas.iter().map(|p| p.pontos).sum()
    }
    /// Distância da trilha em "passos de pirata" (1 unidade do mapa = 10).
    pub fn distancia_passos(&self) -> u32 {
        let mut total = 0f64;
        for par in self.paradas.windows(2) {
            let dx = (par[1].x - par[0].x) as f64;
            let dy = (par[1].y - par[0].y) as f64;
            total += (dx * dx + dy * dy).sqrt() * 10.0;
        }
        total.round() as u32
    }
    pub fn gabarito(&self) -> String {
        let mut s = format!("GABARITO — {} (semente {})\n", self.tema, self.semente);
        for p in &self.paradas {
            s.push_str(&format!(
                "{}. {} [{}]{} — {}\n",
                p.ordem,
                p.local,
                p.codigo,
                if p.tesouro { " ★ TESOURO" } else { "" },
                p.dica
            ));
        }
        s
    }
}

/// Catálogo de esconderijos da ilha: (local, charada, dica, x, y).
pub const CATALOGO: &[(&str, &str, &str, i32, i32)] = &[
    ("Praia da Âncora", "Onde o navio dorme sem cama e a areia guarda pegadas de ferro?", "Perto da âncora enferrujada, sob a concha grande.", 12, 78),
    ("Palmeira Torta", "Tenho cabelos verdes, tronco torto e aponto para o mar sem ter dedos. Quem sou?", "Na sombra da palmeira inclinada, entre as raízes.", 26, 62),
    ("Caverna do Eco", "Falo tudo que você fala, mas nunca começo a conversa.", "Atrás da pedra lisa na entrada da caverna.", 38, 30),
    ("Farol Quebrado", "Já guiei navios com um olho de fogo; hoje meu olho dorme.", "No terceiro degrau da escada do farol.", 84, 18),
    ("Ponte de Cordas", "Balanço sobre o rio, sou feita de nós e só passo um de cada vez.", "Amarrada no corrimão, no meio da ponte.", 52, 48),
    ("Cachoeira do Véu", "Caio sem me machucar e visto um véu de espuma.", "Atrás da cortina d'água, na pedra seca.", 66, 34),
    ("Cemitério de Garrafas", "Guardo mensagens que o mar devolveu, todas de vidro e rolha.", "Dentro da garrafa verde sem rótulo.", 20, 40),
    ("Torre do Papagaio", "Repito o que ouço, visto penas e moro no alto da torre.", "Na gaiola vazia, sob o poleiro.", 72, 58),
    ("Baía dos Caranguejos", "Ando de lado, tenho pinças e moro onde a maré respira.", "Sob a pedra com algas, na maré baixa.", 88, 76),
    ("Floresta dos Sussurros", "Minhas folhas contam segredos quando o vento passa.", "No oco da árvore mais grossa da clareira.", 44, 70),
    ("Pedra da Caveira", "Sorrio sem lábios e vigio a ilha com olhos vazios.", "Na cavidade do olho esquerdo da pedra.", 58, 16),
    ("Cais do Capitão", "Tábuas sobre a água onde o capitão contava suas moedas.", "Sob a última tábua solta do cais.", 8, 22),
];

struct Lcg(u64);
impl Lcg {
    fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

/// Hash FNV-1a estável (não depende de processo nem de versão do Rust).
fn fnv(texto: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in texto.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

const BASE36: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Código textual da pista, ex. `ARA881-K7QX2M-4` (último dígito = conferência).
pub fn codigo(tema: &str, local: &str, ordem: usize) -> String {
    let mut h = fnv(&format!("{tema}|{local}|{ordem}"));
    let mut corpo = String::new();
    for _ in 0..6 {
        corpo.push(BASE36[(h % 36) as usize] as char);
        h /= 36;
    }
    let soma: u32 = corpo.bytes().map(|b| b as u32).sum::<u32>() + ordem as u32;
    format!("ARA881-{corpo}-{}", soma % 10)
}

pub fn codigo_valido(cod: &str) -> bool {
    let partes: Vec<&str> = cod.split('-').collect();
    if partes.len() != 3 || partes[0] != "ARA881" || partes[1].len() != 6 {
        return false;
    }
    if !partes[1].bytes().all(|b| BASE36.contains(&b)) {
        return false;
    }
    // Sem a ordem não dá para fechar a soma; confere formato e dígito.
    partes[2].len() == 1 && partes[2].bytes().all(|b| b.is_ascii_digit())
}

/// "QR textual": grade 11x11 determinística derivada do código, com os
/// três quadrados de mira nos cantos, para imprimir/colar na pista.
pub fn qr_textual(cod: &str) -> Vec<String> {
    let mut rng = Lcg(fnv(cod) | 1);
    let mut grade = vec![vec!['.'; 11]; 11];
    for linha in grade.iter_mut() {
        for cel in linha.iter_mut() {
            if rng.proximo() % 100 < 42 {
                *cel = '#';
            }
        }
    }
    for (ox, oy) in [(0usize, 0usize), (8, 0), (0, 8)] {
        for dy in 0..3 {
            for dx in 0..3 {
                grade[oy + dy][ox + dx] = if dx == 1 && dy == 1 { '#' } else if dx == 1 || dy == 1 { '.' } else { '#' };
            }
        }
    }
    grade.iter().map(|l| l.iter().collect()).collect()
}

pub fn gerar(
    tema: &str,
    semente: u64,
    n_paradas: usize,
    equipes: Vec<String>,
    tempo_min: u32,
    locais_custom: Option<Vec<String>>,
) -> Result<Caca, String> {
    if tema.trim().is_empty() {
        return Err("tema vazio".into());
    }
    if !(3..=10).contains(&n_paradas) {
        return Err("paradas deve ficar entre 3 e 10".into());
    }
    if equipes.is_empty() || equipes.len() > 8 {
        return Err("informe de 1 a 8 equipes".into());
    }
    if !(10..=240).contains(&tempo_min) {
        return Err("tempo_min deve ficar entre 10 e 240".into());
    }
    // Monta a lista de esconderijos (catálogo ou locais do organizador).
    let mut lugares: Vec<(String, String, String, i32, i32)> = match locais_custom {
        Some(locais) => {
            if locais.len() < n_paradas {
                return Err(format!(
                    "locais insuficientes: {} para {} paradas",
                    locais.len(),
                    n_paradas
                ));
            }
            locais
                .into_iter()
                .enumerate()
                .map(|(i, nome)| {
                    let ang = (i as f64) * 2.39996; // espiral áurea no mapa
                    let raio = 14.0 + (i as f64) * 3.4;
                    let x = (50.0 + raio * ang.cos()).round() as i32;
                    let y = (50.0 + raio * ang.sin() * 0.72).round() as i32;
                    (
                        nome.clone(),
                        format!("O capitão escondeu a pista {} perto de «{nome}». Quem procura, acha!", i + 1),
                        format!("Procure com calma em {nome}; a pista está escondida, não enterrada."),
                        x.clamp(6, 94),
                        y.clamp(8, 92),
                    )
                })
                .collect()
        }
        None => CATALOGO
            .iter()
            .map(|(l, c, d, x, y)| (l.to_string(), c.to_string(), d.to_string(), *x, *y))
            .collect(),
    };
    // Embaralha deterministicamente pela semente (Fisher–Yates + LCG).
    let mut rng = Lcg(semente.wrapping_mul(2654435761).wrapping_add(97) | 1);
    for i in (1..lugares.len()).rev() {
        let j = (rng.proximo() % (i as u64 + 1)) as usize;
        lugares.swap(i, j);
    }
    lugares.truncate(n_paradas);
    let paradas = lugares
        .into_iter()
        .enumerate()
        .map(|(i, (local, charada, dica, x, y))| {
            let tesouro = i + 1 == n_paradas;
            Parada {
                ordem: i + 1,
                codigo: codigo(tema, &local, i + 1),
                local,
                charada,
                dica,
                x,
                y,
                pontos: if tesouro { 300 } else { 100 + (i as u32) * 20 },
                tesouro,
            }
        })
        .collect();
    Ok(Caca { tema: tema.trim().to_string(), semente, paradas, equipes, tempo_min })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placar {
    pub pontos: u32,
    pub bonus_tempo: u32,
    pub desconto_dicas: u32,
    pub total: u32,
}

/// Pontuação de uma equipe: soma das paradas achadas + 2/min restante
/// − 30 por dica extra pedida (nunca abaixo de zero).
pub fn pontuar(caca: &Caca, encontradas: usize, dicas_extras: u32, minutos_restantes: u32) -> Placar {
    let n = encontradas.min(caca.paradas.len());
    let pontos: u32 = caca.paradas[..n].iter().map(|p| p.pontos).sum();
    let bonus_tempo = if n == caca.paradas.len() { minutos_restantes * 2 } else { 0 };
    let desconto_dicas = dicas_extras * 30;
    Placar {
        pontos,
        bonus_tempo,
        desconto_dicas,
        total: (pontos + bonus_tempo).saturating_sub(desconto_dicas),
    }
}

pub fn demo() -> Caca {
    gerar(
        "Ilha do Papagaio",
        42,
        6,
        vec!["Tubarões".into(), "Sereias".into(), "Piratas do Quintal".into()],
        60,
        None,
    )
    .expect("demo válida")
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn caca_json(c: &Caca) -> String {
    let paradas: Vec<String> = c
        .paradas
        .iter()
        .map(|p| {
            format!(
                "{{\"ordem\":{},\"local\":\"{}\",\"charada\":\"{}\",\"dica\":\"{}\",\"codigo\":\"{}\",\"x\":{},\"y\":{},\"pontos\":{},\"tesouro\":{}}}",
                p.ordem, esc(&p.local), esc(&p.charada), esc(&p.dica), p.codigo, p.x, p.y, p.pontos, p.tesouro
            )
        })
        .collect();
    let equipes: Vec<String> = c.equipes.iter().map(|e| format!("\"{}\"", esc(e))).collect();
    format!(
        "{{\"tema\":\"{}\",\"semente\":{},\"tempo_min\":{},\"equipes\":[{}],\"distancia_passos\":{},\"pontos_total\":{},\"paradas\":[{}]}}",
        esc(&c.tema), c.semente, c.tempo_min, equipes.join(","), c.distancia_passos(), c.pontos_total(), paradas.join(",")
    )
}

/// Extrai `"chave": "texto"` de um JSON simples (sem crates).
pub fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut saida = String::new();
    let mut chars = resto.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                't' => saida.push('\t'),
                outro => saida.push(outro),
            },
            outro => saida.push(outro),
        }
    }
    None
}

pub fn extrair_numero(corpo: &str, chave: &str) -> Option<u64> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    digitos.parse().ok()
}

/// Extrai `"chave": ["a", "b"]` de um JSON simples.
pub fn extrair_lista(corpo: &str, chave: &str) -> Option<Vec<String>> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('[')?;
    let fim = resto.find(']')?;
    let dentro = &resto[..fim];
    let mut itens = Vec::new();
    let mut atual = String::new();
    let mut dentro_str = false;
    let mut escapado = false;
    for ch in dentro.chars() {
        if escapado {
            atual.push(ch);
            escapado = false;
        } else if ch == '\\' && dentro_str {
            escapado = true;
        } else if ch == '"' {
            if dentro_str {
                itens.push(std::mem::take(&mut atual));
            }
            dentro_str = !dentro_str;
        } else if dentro_str {
            atual.push(ch);
        }
    }
    Some(itens)
}

/// Lê a configuração de uma caça a partir de um texto JSON.
pub fn de_json(texto: &str) -> Result<Caca, String> {
    let tema = extrair_texto(texto, "tema").unwrap_or_else(|| "Caça ao Tesouro".into());
    let semente = extrair_numero(texto, "semente").unwrap_or(42);
    let paradas = extrair_numero(texto, "paradas").unwrap_or(6) as usize;
    let tempo = extrair_numero(texto, "tempo_min").unwrap_or(60) as u32;
    let equipes = extrair_lista(texto, "equipes")
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| vec!["Equipe 1".into()]);
    let locais = extrair_lista(texto, "locais").filter(|l| !l.is_empty());
    gerar(&tema, semente, paradas, equipes, tempo, locais)
}
