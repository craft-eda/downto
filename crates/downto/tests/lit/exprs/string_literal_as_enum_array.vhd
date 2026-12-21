-- A string or bit string literal is an array of a character enumeration
-- type, the one its context requires (LRM 9.3.2, 15.8).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 105..109 "ab" : work.p.ea
-- CHECK-NEXT: 140..144 x"A" : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type e is ('a', 'b', x);
  type ea is array (natural range <>) of e;
  constant s : ea := "ab";
  constant v : bit_vector := x"A";
end;
