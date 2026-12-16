#include <stdint.h>
#include "led-matrix.h"

// The C API's RGBLedMatrix* is a reinterpret_cast of rgb_matrix::RGBMatrix*.
extern "C" void pim_set_luminance_correct(struct RGBLedMatrix *m, bool on) {
  reinterpret_cast<rgb_matrix::RGBMatrix *>(m)->set_luminance_correct(on);
}

extern "C" uint16_t pim_fm6126_reg12, pim_fm6126_reg13;  // from the patched lib

extern "C" void pim_set_fm6126_regs(uint16_t r12, uint16_t r13) {
  pim_fm6126_reg12 = r12;
  pim_fm6126_reg13 = r13;
}
