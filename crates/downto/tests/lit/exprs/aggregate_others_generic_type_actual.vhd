-- A generic constant whose formal is of a generic type has in the instance
-- the subtype of the actual of that type, so with a fully constrained actual
-- an aggregate with others gets its index range there (LRM 6.5.7.2,
-- 9.3.3.3 a).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: work.gpv package t.vhd
-- CHECK-NEXT: work.gt entity t.vhd
-- CHECK-NEXT: work.gt(a) architecture t.vhd
-- CHECK-NEXT:   207..217 3 downto 0 : std.standard.integer range
-- CHECK-NEXT:   207..208 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   216..217 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   277..292 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   288..291 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   353..368 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   364..367 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   375..379 "01" : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t; constant c : t);
end;
package gpv is
  generic (type t; constant c : t; constant d : bit_vector);
end;
entity gt is end;
architecture a of gt is
  subtype word is bit_vector(3 downto 0);
  package ip is new work.gp generic map (t => word, c => (others => '1'));
  package ir is new work.gpv generic map (t => word, c => (others => '1'), d => "01");
begin
end;
