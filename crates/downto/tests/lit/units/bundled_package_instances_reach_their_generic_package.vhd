-- FIXED_PKG instantiates FIXED_GENERIC_PKG, which uses further IEEE packages.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled ieee.fixed_float_types
-- CHECK-NEXT: bundled ieee.fixed_generic_pkg
-- CHECK-NEXT: bundled ieee.fixed_pkg
-- CHECK-NEXT: bundled ieee.numeric_std
-- CHECK-NEXT: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps ieee.fixed_pkg
-- FILE: e.vhd
library ieee;
use ieee.fixed_pkg.all;
entity e is
end;
