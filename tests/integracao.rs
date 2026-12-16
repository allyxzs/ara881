use ara881::{grafico, nucleo, web};

#[test]
fn demo_valores_fixos() {
    let c = nucleo::demo();
    assert_eq!(c.tema, "Ilha do Papagaio");
    assert_eq!(c.paradas.len(), 6);
    assert_eq!(c.pontos_total(), 1000);
    assert_eq!(c.distancia_passos(), 2164);
    assert_eq!(c.paradas[0].local, "Pedra da Caveira");
    assert_eq!(c.paradas[5].local, "Praia da Âncora");
    assert!(c.paradas[5].tesouro);
    assert_eq!(c.paradas[5].pontos, 300);
    assert_eq!(c.equipes.len(), 3);
}

#[test]
fn deterministica_por_semente() {
    let a = nucleo::gerar("X", 7, 5, vec!["A".into()], 45, None).unwrap();
    let b = nucleo::gerar("X", 7, 5, vec!["A".into()], 45, None).unwrap();
    let outra = nucleo::gerar("X", 8, 5, vec!["A".into()], 45, None).unwrap();
    assert_eq!(a, b);
    assert_ne!(
        a.paradas.iter().map(|p| &p.local).collect::<Vec<_>>(),
        outra.paradas.iter().map(|p| &p.local).collect::<Vec<_>>()
    );
}

#[test]
fn paradas_sem_repetir_e_ordenadas() {
    let c = nucleo::gerar("Ilha", 123, 10, vec!["A".into(), "B".into()], 90, None).unwrap();
    let mut locais: Vec<&str> = c.paradas.iter().map(|p| p.local.as_str()).collect();
    locais.sort();
    locais.dedup();
    assert_eq!(locais.len(), 10);
    for (i, p) in c.paradas.iter().enumerate() {
        assert_eq!(p.ordem, i + 1);
        assert_eq!(p.tesouro, i == 9);
    }
}

#[test]
fn parametros_invalidos() {
    assert!(nucleo::gerar("", 1, 6, vec!["A".into()], 60, None).is_err());
    assert!(nucleo::gerar("X", 1, 2, vec!["A".into()], 60, None).is_err());
    assert!(nucleo::gerar("X", 1, 11, vec!["A".into()], 60, None).is_err());
    assert!(nucleo::gerar("X", 1, 6, vec![], 60, None).is_err());
    assert!(nucleo::gerar("X", 1, 6, vec!["A".into()], 5, None).is_err());
}

#[test]
fn codigos_e_qr_textual() {
    let cod = nucleo::codigo("Ilha do Papagaio", "Pedra da Caveira", 1);
    assert_eq!(cod, "ARA881-XQBI28-5");
    assert!(nucleo::codigo_valido(&cod));
    assert!(!nucleo::codigo_valido("ARA881-XXXX-1"));
    assert!(!nucleo::codigo_valido("OUTRO-XQBI28-5"));
    let grade = nucleo::qr_textual(&cod);
    assert_eq!(grade.len(), 11);
    assert!(grade.iter().all(|l| l.chars().count() == 11));
    assert_eq!(grade, nucleo::qr_textual(&cod)); // determinístico
    assert_ne!(grade, nucleo::qr_textual("ARA881-0IBYIW-8"));
    // quadrados de mira nos cantos
    assert_eq!(&grade[0][0..3], "#.#");
    assert_eq!(&grade[1][0..3], ".#.");
}

#[test]
fn pontuacao_com_bonus_e_dicas() {
    let c = nucleo::demo();
    let completo = nucleo::pontuar(&c, 6, 1, 12);
    assert_eq!(completo.pontos, 1000);
    assert_eq!(completo.bonus_tempo, 24);
    assert_eq!(completo.desconto_dicas, 30);
    assert_eq!(completo.total, 994);
    let parcial = nucleo::pontuar(&c, 3, 0, 30);
    assert_eq!(parcial.pontos, 360); // 100+120+140, sem bônus
    assert_eq!(parcial.bonus_tempo, 0);
    assert_eq!(nucleo::pontuar(&c, 0, 99, 0).total, 0); // nunca negativo
}

#[test]
fn gabarito_lista_locais_e_tesouro() {
    let g = nucleo::demo().gabarito();
    assert!(g.contains("GABARITO"));
    assert!(g.contains("Pedra da Caveira"));
    assert!(g.contains("Praia da Âncora"));
    assert!(g.contains("★ TESOURO"));
}

#[test]
fn locais_customizados_do_organizador() {
    let c = nucleo::de_json(
        r#"{"tema":"Festa no Quintal","semente":3,"paradas":4,"tempo_min":40,
            "equipes":["Azul","Verde"],
            "locais":["Garagem","Jardim","Varanda","Cozinha","Portão"]}"#,
    )
    .unwrap();
    assert_eq!(c.tema, "Festa no Quintal");
    assert_eq!(c.paradas.len(), 4);
    assert_eq!(c.equipes, ["Azul", "Verde"]);
    assert!(c.paradas.iter().all(|p| ["Garagem", "Jardim", "Varanda", "Cozinha", "Portão"].contains(&p.local.as_str())));
    assert!(nucleo::de_json(r#"{"paradas":6,"locais":["Só um"]}"#).is_err());
}

#[test]
fn json_da_demo() {
    let j = nucleo::caca_json(&nucleo::demo());
    assert!(j.contains("\"tema\":\"Ilha do Papagaio\""));
    assert!(j.contains("\"semente\":42"));
    assert!(j.contains("\"distancia_passos\":2164"));
    assert!(j.contains("\"tesouro\":true"));
    assert_eq!(j, nucleo::caca_json(&nucleo::demo()));
}

#[test]
fn grafico_deterministico_com_x() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("mapa da caça"));
    assert!(svg.contains("o X marca o tesouro"));
    assert!(svg.contains("Praia da Âncora"));
    assert!(svg.contains("#b3231b")); // X vermelho
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara881\",\"porta\":8810}");
    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Caça ao Tesouro"));
    assert!(corpo.contains("bussola"));
    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"semente\":42"));
    let (status, _, corpo) = web::tratar(
        "POST",
        "/api/gerar",
        "{\"tema\":\"Ilha Nova\",\"semente\":9,\"paradas\":4,\"tempo_min\":45,\"equipes\":[\"A\",\"B\"]}",
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("\"tema\":\"Ilha Nova\""));
    let (status, _, _) = web::tratar("POST", "/api/gerar", "{\"paradas\":99}");
    assert_eq!(status, 400);
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
