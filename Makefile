.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1491 demo
serve: build
	./bin/ara1491 serve
grafico: build
	./bin/ara1491 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1491 grafico /tmp/ara1491-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1491-grafico-check.svg
	./bin/ara1491 demo > /dev/null
	./bin/ara1491 plan exemplo/ano.json > /dev/null
clean:
	cargo clean
