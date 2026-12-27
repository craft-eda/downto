-- The mathematical packages, and FIXED_PKG and FLOAT_PKG, which are instances
-- that the library has: their subprograms are named through the instance. In
-- an instance of the user the same subprogram is a callee with its body, whose
-- operations are those of the other packages (DS-10, DS-11, LRM 4.9, 16.6,
-- 16.10, 16.11).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: r1 <= ieee.math_real.sqrt[std.standard.real return std.standard.real](r) : type {{[0-9]+}}
-- CHECK: z1 <= ieee.math_complex."+"[ieee.math_complex.complex, ieee.math_complex.complex return ieee.math_complex.complex](z, z) : type {{[0-9]+}}
-- CHECK: x1 <= ieee.fixed_pkg."+"[ieee.fixed_generic_pkg.unresolved_sfixed, ieee.fixed_generic_pkg.unresolved_sfixed return ieee.fixed_generic_pkg.unresolved_sfixed](x, x) as type {{[0-9]+}}
-- CHECK: f1 <= ieee.float_pkg."+"[ieee.float_generic_pkg.unresolved_float, ieee.float_generic_pkg.unresolved_float return ieee.float_generic_pkg.unresolved_float](f, f) as type {{[0-9]+}}
-- CHECK: t <= subprogram 1(o) : type {{[0-9]+}}
-- CHECK: subprogram 0: function work.top(rtl).own.to_sulv[ieee.fixed_generic_pkg.unresolved_sfixed return ieee.std_logic_1164.std_ulogic_vector] return type {{[0-9]+}} in block 0
-- CHECK: subprogram 1: function work.top(rtl).own.is_x[ieee.fixed_generic_pkg.unresolved_sfixed return std.standard.boolean] return type {{[0-9]+}} in block 0
-- CHECK: argslv := subprogram 0(arg) as type {{[0-9]+}}
-- CHECK: return value ieee.std_logic_1164.is_x[ieee.std_logic_1164.std_ulogic_vector return std.standard.boolean](argslv) : type {{[0-9]+}}
-- FILE: t.vhd
library ieee;
entity top is
  port (r : in real; z : in ieee.math_complex.complex;
        x : in ieee.fixed_pkg.sfixed(3 downto -2); f : in ieee.float_pkg.float32);
end entity;
architecture rtl of top is
  package own is new ieee.fixed_generic_pkg;
  signal r1 : real;
  signal z1 : ieee.math_complex.complex;
  signal x1 : ieee.fixed_pkg.sfixed(4 downto -2);
  signal f1 : ieee.float_pkg.float32;
  signal o : own.sfixed(3 downto -2);
  signal t : boolean;
begin
  r1 <= ieee.math_real.sqrt(r);
  z1 <= ieee.math_complex."+"(z, z);
  x1 <= ieee.fixed_pkg."+"(x, x);
  f1 <= ieee.float_pkg."+"(f, f);
  t <= own.is_x(o);
end architecture;
