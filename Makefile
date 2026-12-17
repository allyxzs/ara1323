.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1323 demo
grafico: build
	./bin/ara1323 grafico assets/grafico.svg
serve: build
	./bin/ara1323 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1323 grafico /tmp/ara1323-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1323-grafico-check.svg
	./bin/ara1323 demo > /dev/null
	./bin/ara1323 explore exemplo/rede.json > /dev/null
clean:
	cargo clean
