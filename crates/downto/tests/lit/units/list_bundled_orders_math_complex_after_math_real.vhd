-- MATH_COMPLEX uses WORK.MATH_REAL, which in IEEE denotes the bundled MATH_REAL.
-- RUN: downto units --list-bundled e.vhd | FileCheck %s
-- CHECK: ieee.math_complex package
-- CHECK-NEXT: deps ieee.math_real
-- CHECK: order ieee.math_real
-- CHECK: order ieee.math_complex
-- CHECK: order ieee.math_complex body
-- FILE: e.vhd
entity e is
end;
