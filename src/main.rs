use ara881::{grafico, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 881 Caça ao Tesouro — pistas, mapas e equipes, na sua máquina.

Uso:
  ara881 demo [--json]                 demonstração determinística (Ilha do Papagaio, semente 42)
  ara881 gerar <config.json> [--mapa mapa.svg] [--gabarito] [--json]
                                       gera a trilha a partir do JSON (ver exemplo/caca.json)
  ara881 pontuar <config.json> --achadas 6 [--dicas 1] [--restam 12]
                                       placar de uma equipe
  ara881 grafico [arquivo]             mapa SVG da demo
  ara881 serve [--porta 8810]          mapa enrolado em 127.0.0.1:8810
  ara881 --version | --help
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn imprimir(c: &nucleo::Caca, gabarito: bool) {
    println!(
        "{} · semente {} · {} paradas · {} passos de pirata · {} pontos · {} min",
        c.tema,
        c.semente,
        c.paradas.len(),
        c.distancia_passos(),
        c.pontos_total(),
        c.tempo_min
    );
    println!("Equipes: {}", c.equipes.join(", "));
    for p in &c.paradas {
        println!(
            "  Pista {} ({} pts){}: {}",
            p.ordem,
            p.pontos,
            if p.tesouro { " ★" } else { "" },
            p.charada
        );
        println!("      código {}", p.codigo);
        for linha in nucleo::qr_textual(&p.codigo) {
            println!("      {linha}");
        }
    }
    if gabarito {
        println!("\n{}", c.gabarito());
    }
}

fn ler_config(args: &[String]) -> Result<nucleo::Caca, String> {
    let arquivo = args
        .get(1)
        .filter(|a| !a.starts_with('-'))
        .ok_or("informe o arquivo JSON de configuração")?;
    let texto = std::fs::read_to_string(arquivo)
        .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
    nucleo::de_json(&texto)
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let c = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::caca_json(&c));
            } else {
                println!("ARA 881 · Caça ao Tesouro — demo determinística");
                imprimir(&c, args.iter().any(|a| a == "--gabarito"));
            }
        }
        Some("gerar") => {
            let c = ler_config(&args)?;
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::caca_json(&c));
            } else {
                imprimir(&c, args.iter().any(|a| a == "--gabarito"));
            }
            if let Some(mapa) = valor(&args, "--mapa") {
                if let Some(pasta) = std::path::Path::new(&mapa).parent() {
                    if !pasta.as_os_str().is_empty() {
                        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(&mapa, grafico::mapa_svg(&c)).map_err(|e| e.to_string())?;
                println!("mapa escrito em {mapa}");
            }
        }
        Some("pontuar") => {
            let c = ler_config(&args)?;
            let achadas: usize = valor(&args, "--achadas")
                .ok_or("informe --achadas N")?
                .parse()
                .map_err(|_| "achadas inválido".to_string())?;
            let dicas: u32 = valor(&args, "--dicas")
                .map(|v| v.parse().map_err(|_| "dicas inválido".to_string()))
                .transpose()?
                .unwrap_or(0);
            let restam: u32 = valor(&args, "--restam")
                .map(|v| v.parse().map_err(|_| "restam inválido".to_string()))
                .transpose()?
                .unwrap_or(0);
            let p = nucleo::pontuar(&c, achadas, dicas, restam);
            println!(
                "Placar: {} pts de pistas + {} de bônus de tempo − {} de dicas = {} pts",
                p.pontos, p.bonus_tempo, p.desconto_dicas, p.total
            );
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pasta) = std::path::Path::new(&arquivo).parent() {
                if !pasta.as_os_str().is_empty() {
                    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&arquivo, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8810);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => println!("ARA 881 Caça ao Tesouro {VERSAO}"),
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
