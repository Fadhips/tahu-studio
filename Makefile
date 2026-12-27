VERSION := $(shell sed -n 's/^Version: //p' package/DEBIAN/control)
.PHONY: deb test
test:
	cargo test --locked
deb:
	cargo build --release --locked
	install -Dm755 target/release/tahu-studio package/usr/bin/tahu-studio
	install -Dm644 NOTICE package/usr/share/doc/tahu-studio/copyright
	install -m644 LICENSE LICENSE-Sora docs/PANDUAN.md package/usr/share/doc/tahu-studio/
	chmod 755 package package/DEBIAN
	chmod -R a+rX package/usr
	chmod 644 package/DEBIAN/control
	dpkg-deb --root-owner-group -Zxz --build package ../tahu-studio_$(VERSION)_amd64.deb
