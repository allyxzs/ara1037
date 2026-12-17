.PHONY: build test demo grafico serve assets check clean

build:
	./bin/ara1037 --version

test:
	cargo test

demo:
	./bin/ara1037 demo

grafico:
	./bin/ara1037 grafico assets/grafico.svg

serve:
	./bin/ara1037 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara1037 grafico /tmp/ara1037-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1037-grafico-check.svg
	./bin/ara1037 demo > /dev/null
	./bin/ara1037 lookup exemplo/exemplo.json > /dev/null

clean:
	cargo clean
