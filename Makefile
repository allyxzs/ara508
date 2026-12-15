# ARA 508 — Terceira Idade
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara508 demo

serve: build
	./bin/ara508 serve

grafico: build
	./bin/ara508 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara508 demo > /dev/null
	./bin/ara508 rotina exemplo/rotina.json --data 2026-12-15 --hora 09:30
	./bin/ara508 grafico /tmp/grafico-508.svg
	diff assets/grafico.svg /tmp/grafico-508.svg

clean:
	cargo clean
