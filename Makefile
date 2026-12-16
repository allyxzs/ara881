# ARA 881 — Caça ao Tesouro
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara881 demo

serve: build
	./bin/ara881 serve

grafico: build
	./bin/ara881 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara881 grafico /tmp/grafico-881.svg
	diff assets/grafico.svg /tmp/grafico-881.svg

clean:
	cargo clean
