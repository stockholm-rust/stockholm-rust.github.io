.PHONY: dev build

dev:
	TRUNK_LOG=info trunk serve --open

build:
	trunk build
