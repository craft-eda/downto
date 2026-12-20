-- A library clause makes the logical name of a library directly visible
-- (LRM 13.2), so util.pkg.c is an expanded name through library util and
-- package pkg (LRM 8.3).
-- RUN: downto bind --unit work.e util=pkg.vhd e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 56..57 e -> work.e@entity
-- CHECK-NEXT: 76..83 integer -> std.standard.integer@type
-- CHECK-NEXT: 87..91 util -> util@library
-- CHECK-NEXT: 92..95 pkg -> util.pkg@package
-- CHECK-NEXT: 96..97 c -> util.pkg.c@constant
-- FILE: pkg.vhd
package pkg is
  constant c : integer := 3;
end package;
-- FILE: e.vhd
library util;
entity e is
end entity;
architecture a of e is
  constant k : integer := util.pkg.c;
begin
end architecture;
