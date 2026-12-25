-- The units of a physical type are those its own declaration has, also where
-- a package within the same package has units of the same names (DS-3, LRM
-- 5.2.4.1, 12.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   type [[X:[0-9]+]]: len_t = work.a.len_t physical (um = 1, mm = 1000) range 0 um to 1000 um
-- CHECK-NEXT:   type [[Y:[0-9]+]]: len_t = work.a.b.len_t physical (um = 1, mm = 7) range 0 um to 9 um
-- CHECK-NEXT:   port x : in type [[X]], unresolved at
-- CHECK-NEXT:   port y : in type [[Y]], unresolved at
-- FILE: t.vhd
package a is
  type len_t is range 0 to 1000 units um; mm = 1000 um; end units;
  package b is
    type len_t is range 0 to 9 units um; mm = 7 um; end units;
  end package;
end package;
entity top is
  port (
    x : in work.a.len_t;
    y : in work.a.b.len_t);
end entity;
architecture rtl of top is
begin
end architecture;
