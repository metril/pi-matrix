PI_MATRIX_VERSION = local
PI_MATRIX_SITE = $(PIM_APP_DIR)
PI_MATRIX_SITE_METHOD = local

PI_MATRIX_UNITS = pi-matrix.service pi-matrix-fans.service
PI_MATRIX_DROPIN = $(TARGET_DIR)/usr/lib/systemd/system/pi-matrix.service.d/10-broken-test.conf

# Base glibc version, e.g. 2.41 from 2.41-167-g<sha>.
PI_MATRIX_GLIBC = $(word 1,$(subst -,$(space),$(GLIBC_VERSION)))

define PI_MATRIX_BUILD_CMDS
	@max=$$(tr -d '[:space:]' < $(@D)/MAX_GLIBC); max=$${max#GLIBC_}; \
	if [ -z "$$max" ] || \
	   [ "$$(printf '%s\n%s\n' "$$max" $(PI_MATRIX_GLIBC) | sort -V | tail -n1)" != "$(PI_MATRIX_GLIBC)" ]; then \
		echo "pi-matrix needs glibc $$max, image has $(PI_MATRIX_GLIBC)" >&2; exit 1; \
	fi
	@for f in pi-matrix pi-matrix-fans; do \
		$(TARGET_READELF) -h $(@D)/$$f | grep -q 'Machine:.*AArch64' || \
			{ echo "$$f is not an aarch64 ELF" >&2; exit 1; }; \
	done
endef

define PI_MATRIX_INSTALL_TARGET_CMDS
	$(INSTALL) -D -m 0755 $(@D)/pi-matrix $(TARGET_DIR)/usr/local/bin/pi-matrix
	$(INSTALL) -D -m 0755 $(@D)/pi-matrix-fans $(TARGET_DIR)/usr/local/bin/pi-matrix-fans
	$(INSTALL) -D -m 0644 $(@D)/VERSION $(TARGET_DIR)/usr/share/pi-matrix/app-version
	$(foreach u,$(PI_MATRIX_UNITS),\
		$(INSTALL) -D -m 0644 $(@D)/systemd/$(u) $(TARGET_DIR)/usr/lib/systemd/system/$(u)$(sep))
	$(INSTALL) -d $(TARGET_DIR)/usr/lib/systemd/system-preset
	printf 'enable pi-matrix.service\nenable pi-matrix-fans.service\n' \
		> $(TARGET_DIR)/usr/lib/systemd/system-preset/50-pi-matrix.preset
	rm -f $(PI_MATRIX_DROPIN)
	$(if $(BR2_PACKAGE_PI_MATRIX_BROKEN_TEST),\
		$(INSTALL) -d $(dir $(PI_MATRIX_DROPIN)); \
		printf '[Service]\nExecStart=\nExecStart=/bin/false\n' > $(PI_MATRIX_DROPIN))
endef

$(eval $(generic-package))
