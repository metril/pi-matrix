#include <stdint.h>
#include <string.h>
#include "led-matrix.h"

// The C API's RGBLedMatrix* is a reinterpret_cast of rgb_matrix::RGBMatrix*.
extern "C" void pim_set_luminance_correct(struct RGBLedMatrix *m, bool on) {
  reinterpret_cast<rgb_matrix::RGBMatrix *>(m)->set_luminance_correct(on);
}

extern "C" uint16_t pim_fm6126_reg12, pim_fm6126_reg13;  // from the patched lib
extern "C" uint32_t pim_fm6126_keep_bits;

// keep: GPIO bits the FM6126A init (also each reinit) must never drive.
extern "C" void pim_set_fm6126_regs(uint16_t r12, uint16_t r13, uint32_t keep) {
  pim_fm6126_reg12 = r12;
  pim_fm6126_reg13 = r13;
  pim_fm6126_keep_bits = keep;
}

extern "C" uint16_t pim_lut[3][256];  // from the patched lib
extern "C" bool pim_lut_on;

// 3 x 256 entries (R, G, B), 11-bit output values.
extern "C" void pim_set_lut(const uint16_t *lut768) {
  memcpy(pim_lut, lut768, sizeof(pim_lut));
  pim_lut_on = true;
}
