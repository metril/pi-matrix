PI_MATRIX_VERSION = local
PI_MATRIX_SITE = $(PIM_APP_DIR)
PI_MATRIX_SITE_METHOD = local

# Every unit shipped in app/systemd is installed and enabled; the root helper is mandatory.
PI_MATRIX_BINS = pi-matrix pi-matrix-fans pi-matrix-helper
PI_MATRIX_DROPIN = $(TARGET_DIR)/usr/lib/systemd/system/pi-matrix.service.d/10-broken-test.conf
PI_MATRIX_PRESET = $(TARGET_DIR)/usr/lib/systemd/system-preset/50-pi-matrix.preset

define PI_MATRIX_BUILD_CMDS
	@max=$$(tr -d '[:space:]' < $(@D)/MAX_GLIBC); max=$${max#GLIBC_}; \
	have=$$(printf '#include <features.h>\n__GLIBC__.__GLIBC_MINOR__\n' | $(TARGET_CC) -E -P -x c - | tr -d ' \n'); \
	if [ -z "$$max" ] || [ -z "$$have" ] || \
	   [ "$$(printf '%s\n%s\n' "$$max" "$$have" | sort -V | tail -n1)" != "$$have" ]; then \
		echo "pi-matrix needs glibc $$max, image has $$have" >&2; exit 1; \
	fi
	@for f in $(PI_MATRIX_BINS); do \
		[ -f $(@D)/$$f ] || { echo "app bundle lacks $$f" >&2; exit 1; }; \
		$(TARGET_READELF) -h $(@D)/$$f | grep -q 'Machine:.*AArch64' || \
			{ echo "$$f is not an aarch64 ELF" >&2; exit 1; }; \
	done
	@[ -f $(@D)/systemd/pi-matrix-helper.service ] || { echo "app bundle lacks pi-matrix-helper.service" >&2; exit 1; }
endef

define PI_MATRIX_INSTALL_TARGET_CMDS
	$(foreach b,$(PI_MATRIX_BINS),\
		$(INSTALL) -D -m 0755 $(@D)/$(b) $(TARGET_DIR)/usr/local/bin/$(b)$(sep))
	$(INSTALL) -D -m 0644 $(@D)/VERSION $(TARGET_DIR)/usr/share/pi-matrix/app-version
	$(INSTALL) -d $(dir $(PI_MATRIX_PRESET))
	: > $(PI_MATRIX_PRESET)
	for u in $(@D)/systemd/*.service $(@D)/systemd/*.socket; do \
		[ -f $$u ] || continue; \
		$(INSTALL) -D -m 0644 $$u $(TARGET_DIR)/usr/lib/systemd/system/$$(basename $$u); \
		echo "enable $$(basename $$u)" >> $(PI_MATRIX_PRESET); \
	done
	# tmpfiles.d snippets shipped by the app (*.tmpfiles or *.conf in app/systemd); none is fine.
	for t in $(@D)/systemd/*.tmpfiles $(@D)/systemd/*.conf; do \
		[ -f $$t ] || continue; \
		n=$$(basename $$t); n=$${n%.tmpfiles}; n=$${n%.conf}; \
		$(INSTALL) -D -m 0644 $$t $(TARGET_DIR)/usr/lib/tmpfiles.d/$$n.conf; \
	done
	grep -qx 'enable pi-matrix-helper.service' $(PI_MATRIX_PRESET)
	$(RM) -f $(PI_MATRIX_DROPIN)
	$(if $(BR2_PACKAGE_PI_MATRIX_BROKEN_TEST),\
		$(INSTALL) -d $(dir $(PI_MATRIX_DROPIN)); \
		printf '[Service]\nExecStart=\nExecStart=/bin/false\n' > $(PI_MATRIX_DROPIN))
endef

$(eval $(generic-package))
