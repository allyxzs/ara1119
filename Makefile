.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1119 demo
serve: build
	./bin/ara1119 serve
grafico: build
	./bin/ara1119 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1119 grafico /tmp/ara1119-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1119-grafico-check.svg
	./bin/ara1119 demo > /dev/null
	./bin/ara1119 plan exemplo/plano.json > /dev/null
clean:
	cargo clean
