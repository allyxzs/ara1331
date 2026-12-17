.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1331 demo
serve: build
	./bin/ara1331 serve
grafico: build
	./bin/ara1331 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1331 grafico /tmp/ara1331-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1331-grafico-check.svg
	./bin/ara1331 demo > /dev/null
	./bin/ara1331 plan exemplo/livros.json > /dev/null
clean:
	cargo clean
