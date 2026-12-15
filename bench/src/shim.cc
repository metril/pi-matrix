#include "led-matrix.h"

// The C API's RGBLedMatrix* is a reinterpret_cast of rgb_matrix::RGBMatrix*.
extern "C" void bench_set_luminance_correct(struct RGBLedMatrix *m, bool on) {
  reinterpret_cast<rgb_matrix::RGBMatrix *>(m)->set_luminance_correct(on);
}
